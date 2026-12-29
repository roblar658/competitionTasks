use std::cmp::Ordering;
use std::io::{self, Read};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let n = b.len();
        while self.pos < n && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < n && b[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < n && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let m = sc.next_i64() as usize;
    let p_cnt = sc.next_i64() as usize;
    let budget = sc.next_i64() as usize;

    let mut q_cand = [0i64; 16];
    for q in q_cand.iter_mut().take(p_cnt) {
        *q = sc.next_i64();
    }

    let mut w = [0i64; 64];
    for wk in &mut w {
        *wk = sc.next_i64();
    }

    let mut cols_nz: [Vec<usize>; 64] = std::array::from_fn(|_| Vec::with_capacity(m));
    let mut max_a = 0usize;
    for _ in 0..m {
        for col in &mut cols_nz {
            let v = sc.next_i64().unsigned_abs() as usize;
            if v != 0 {
                col.push(v);
                if v > max_a {
                    max_a = v;
                }
            }
        }
    }

    let mut bl_bits = vec![1usize; max_a + 1];
    for (v, slot) in bl_bits.iter_mut().enumerate().skip(1) {
        *slot = 2 + (((usize::BITS - v.leading_zeros()) as usize) << 1);
    }

    let mut err_tbls = vec![vec![0i64; max_a + 1]; p_cnt];
    let mut bit_tbls = vec![vec![1usize; max_a + 1]; p_cnt];
    for p in 0..p_cnt {
        let q = q_cand[p];
        let qh = q >> 1;
        let et = &mut err_tbls[p];
        let bt = &mut bit_tbls[p];
        for a in 1..=max_a {
            let a_i = a as i64;
            let v = (a_i + qh) / q;
            let d = a_i - v * q;
            et[a] = d * d;
            bt[a] = bl_bits[v as usize];
        }
    }

    let mut base_r: usize = 0;
    let mut base_d: i64 = 0;
    let mut groups: Vec<Vec<(usize, i64)>> = Vec::with_capacity(64);
    let mut opts_buf: Vec<(usize, i64)> = Vec::with_capacity(p_cnt);

    for k in 0..64 {
        let nz = &cols_nz[k];
        if nz.is_empty() {
            base_r += m;
            continue;
        }
        let n_zero = m - nz.len();
        let wk = w[k];
        opts_buf.clear();
        for p in 0..p_cnt {
            let bt = &bit_tbls[p];
            let et = &err_tbls[p];
            let mut r = n_zero;
            let mut d_sum = 0i64;
            for &a in nz {
                r += bt[a];
                d_sum += et[a];
            }
            opts_buf.push((r, wk * d_sum));
        }
        opts_buf.sort_unstable();
        let (r0, d0) = opts_buf[0];
        base_r += r0;
        base_d += d0;
        let mut last_d = d0;
        let mut pareto = Vec::with_capacity(p_cnt);
        for &(r, d) in &opts_buf[1..] {
            if d < last_d {
                pareto.push((r - r0, d0 - d));
                last_d = d;
            }
        }
        if !pareto.is_empty() {
            groups.push(pareto);
        }
    }

    if base_r > budget {
        println!("-1 -1");
        return;
    }
    let b_rem = budget - base_r;

    let mut active: Vec<Vec<(usize, i64)>> = Vec::with_capacity(groups.len());
    let mut max_sum_dr = 0usize;
    let mut max_sum_g = 0i64;
    for pareto in groups {
        let filt: Vec<(usize, i64)> = pareto.into_iter().filter(|&(dr, _)| dr <= b_rem).collect();
        if !filt.is_empty() {
            let last = *filt.last().unwrap();
            max_sum_dr += last.0;
            max_sum_g += last.1;
            active.push(filt);
        }
    }

    if max_sum_dr <= b_rem {
        println!("{} {}", base_d - max_sum_g, base_r + max_sum_dr);
        return;
    }

    // Exact Integer Lagrangian Relaxation (Dyer-Zemel Upper Hull) + Reduced-Cost Fixing
    let g_cnt = active.len();
    let mut full_groups: Vec<Vec<(usize, i64)>> = Vec::with_capacity(g_cnt);
    let mut segs: Vec<(i64, usize, usize, usize, i64)> = Vec::with_capacity(g_cnt * p_cnt);
    let mut hull: Vec<(usize, i64)> = Vec::with_capacity(p_cnt + 1);

    for (gi, opts) in active.iter().enumerate() {
        let mut fg = Vec::with_capacity(opts.len() + 1);
        fg.push((0usize, 0i64));
        fg.extend_from_slice(opts);
        full_groups.push(fg);

        hull.clear();
        hull.push((0usize, 0i64));
        for &(r, g) in opts {
            while hull.len() >= 2 {
                let (r1, g1) = hull[hull.len() - 2];
                let (r2, g2) = hull[hull.len() - 1];
                let lhs = (g - g2) as i128 * (r2 - r1) as i128;
                let rhs = (g2 - g1) as i128 * (r - r2) as i128;
                if lhs >= rhs {
                    hull.pop();
                } else {
                    break;
                }
            }
            hull.push((r, g));
        }
        for j in 1..hull.len() {
            let dr = hull[j].0 - hull[j - 1].0;
            let dg = hull[j].1 - hull[j - 1].1;
            segs.push((dg, dr, gi, hull[j].0, hull[j].1));
        }
    }

    segs.sort_unstable_by(|a, b| {
        let lhs = (a.0 as i128) * (b.1 as i128);
        let rhs = (b.0 as i128) * (a.1 as i128);
        match rhs.cmp(&lhs) {
            Ordering::Equal => a.1.cmp(&b.1),
            ord => ord,
        }
    });

    let mut cur_r = 0usize;
    let mut cur_g = 0i64;
    let mut grp_r = vec![0usize; g_cnt];
    let mut grp_g = vec![0i64; g_cnt];
    let mut p_crit = 0i128;
    let mut q_crit = 1i128;

    for &(dg, dr, gi, nr, ng) in &segs {
        if cur_r + dr <= b_rem {
            cur_r += dr;
            cur_g += dg;
            grp_r[gi] = nr;
            grp_g[gi] = ng;
        } else {
            p_crit = dg as i128;
            q_crit = dr as i128;
            break;
        }
    }

    // Tighten integer lower bound greedily
    let mut rem_b = b_rem - cur_r;
    while rem_b > 0 {
        let mut best_gi: Option<usize> = None;
        let mut best_opt = (0usize, 0i64);
        let mut best_dg = 0i128;
        let mut best_dr = 1i128;
        for gi in 0..g_cnt {
            let cr = grp_r[gi];
            let cg = grp_g[gi];
            for &(r, g) in &full_groups[gi] {
                if r > cr && r - cr <= rem_b && g > cg {
                    let dr = (r - cr) as i128;
                    let dg = (g - cg) as i128;
                    if best_gi.is_none() || dg * best_dr > best_dg * dr {
                        best_gi = Some(gi);
                        best_opt = (r, g);
                        best_dg = dg;
                        best_dr = dr;
                    }
                }
            }
        }
        if let Some(gi) = best_gi {
            grp_r[gi] = best_opt.0;
            grp_g[gi] = best_opt.1;
            cur_g += best_dg as i64;
            rem_b -= best_dr as usize;
        } else {
            break;
        }
    }

    let lb = cur_g as i128;

    let mut z_q = p_crit * (b_rem as i128);
    let mut m_vals = vec![0i128; g_cnt];
    let mut lag_lists: Vec<Vec<i128>> = Vec::with_capacity(g_cnt);
    for gi in 0..g_cnt {
        let fg = &full_groups[gi];
        let mut lv = Vec::with_capacity(fg.len());
        let mut mv = i128::MIN;
        for &(r, g) in fg {
            let v = q_crit * (g as i128) - p_crit * (r as i128);
            if v > mv {
                mv = v;
            }
            lv.push(v);
        }
        m_vals[gi] = mv;
        z_q += mv;
        lag_lists.push(lv);
    }

    let gap_q = z_q - q_crit * lb;

    let mut fixed_r = 0usize;
    let mut fixed_g = 0i64;
    let mut rem_groups: Vec<Vec<(usize, i64)>> = Vec::with_capacity(g_cnt);

    for gi in 0..g_cnt {
        let mv = m_vals[gi];
        let lv = &lag_lists[gi];
        let fg = &full_groups[gi];
        let mut surv: Vec<(usize, i64)> = Vec::with_capacity(fg.len());
        for i in 0..fg.len() {
            if mv - lv[i] <= gap_q {
                surv.push(fg[i]);
            }
        }
        if surv.len() == 1 {
            fixed_r += surv[0].0;
            fixed_g += surv[0].1;
        } else {
            let (r0, g0) = surv[0];
            fixed_r += r0;
            fixed_g += g0;
            let shifted: Vec<(usize, i64)> =
                surv[1..].iter().map(|&(r, g)| (r - r0, g - g0)).collect();
            rem_groups.push(shifted);
        }
    }

    let b_sub = b_rem - fixed_r;
    if rem_groups.is_empty() {
        println!("{} {}", base_d - fixed_g, base_r + fixed_r);
        return;
    }

    let mut final_groups: Vec<Vec<(usize, i64)>> = Vec::with_capacity(rem_groups.len());
    let mut max_sub_dr = 0usize;
    let mut max_sub_g = 0i64;
    for opts in rem_groups {
        let filt: Vec<(usize, i64)> = opts.into_iter().filter(|&(dr, _)| dr <= b_sub).collect();
        if !filt.is_empty() {
            let last = *filt.last().unwrap();
            max_sub_dr += last.0;
            max_sub_g += last.1;
            final_groups.push(filt);
        }
    }

    if max_sub_dr <= b_sub {
        println!(
            "{} {}",
            base_d - fixed_g - max_sub_g,
            base_r + fixed_r + max_sub_dr
        );
        return;
    }

    let r_lo_total = (b_rem as i128 - (gap_q / p_crit)).max(0) as usize;
    let r_lo_sub = r_lo_total.saturating_sub(fixed_r);

    final_groups.sort_unstable_by_key(|g| g.last().unwrap().0);
    let mut dp = vec![0i64; b_sub + 1];
    let mut ndp = vec![0i64; b_sub + 1];
    let mut cur_cap = 0usize;

    for opts in &final_groups {
        let new_cap = (cur_cap + opts.last().unwrap().0).min(b_sub);
        let fill_v = dp[cur_cap];
        for slot in &mut dp[(cur_cap + 1)..=new_cap] {
            *slot = fill_v;
        }
        ndp[..=new_cap].copy_from_slice(&dp[..=new_cap]);
        for &(dr, gain) in opts {
            let src = &dp[..=(new_cap - dr)];
            let dst = &mut ndp[dr..=new_cap];
            for (d, &s) in dst.iter_mut().zip(src.iter()) {
                let cand = s + gain;
                if cand > *d {
                    *d = cand;
                }
            }
        }
        std::mem::swap(&mut dp, &mut ndp);
        cur_cap = new_cap;
    }

    let best_sub_g = dp[cur_cap];
    let start_idx = r_lo_sub.min(cur_cap);
    let mut best_sub_r = cur_cap;
    for r in start_idx..=cur_cap {
        if dp[r] == best_sub_g {
            best_sub_r = r;
            break;
        }
    }

    println!(
        "{} {}",
        base_d - fixed_g - best_sub_g,
        base_r + fixed_r + best_sub_r
    );
}
