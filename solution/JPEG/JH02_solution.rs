use std::fmt::Write as FmtWrite;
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
        let mut val: i64 = 0;
        while self.pos < n && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        val
    }
}

const INF: i64 = 1i64 << 60;

#[inline]
fn huff_cost_small(arr: &mut [i64; 17], m: usize) -> i64 {
    match m {
        0 => 0,
        1 => arr[0],
        2 => arr[0] + arr[1],
        3 => {
            // Sort 3 elements in-place
            if arr[0] > arr[1] {
                arr.swap(0, 1);
            }
            if arr[1] > arr[2] {
                arr.swap(1, 2);
                if arr[0] > arr[1] {
                    arr.swap(0, 1);
                }
            }
            2 * (arr[0] + arr[1]) + arr[2]
        }
        _ => {
            // Insertion sort for m <= 16
            for i in 1..m {
                let key = arr[i];
                let mut j = i;
                while j > 0 && arr[j - 1] > key {
                    arr[j] = arr[j - 1];
                    j -= 1;
                }
                arr[j] = key;
            }
            arr[m] = INF;
            let mut q = [0i64; 16];
            let mut i = 0usize;
            let mut j = 0usize;
            let mut qlen = 0usize;
            let mut tot = 0i64;
            for _ in 0..(m - 1) {
                let x = if j < qlen && q[j] < arr[i] {
                    let v = q[j];
                    j += 1;
                    v
                } else {
                    let v = arr[i];
                    i += 1;
                    v
                };
                let y = if j < qlen && q[j] < arr[i] {
                    let v = q[j];
                    j += 1;
                    v
                } else {
                    let v = arr[i];
                    i += 1;
                    v
                };
                let s = x + y;
                tot += s;
                q[qlen] = s;
                qlen += 1;
            }
            tot
        }
    }
}

struct Solver {
    a_cnt: usize,
    h_dht: i64,
    stride: usize,
    pref: Vec<[i64; 16]>,
    base_lb: Vec<i64>,
    reg_cache: Vec<i64>,
}

impl Solver {
    #[inline]
    fn get_regret(&mut self, l: usize, r: usize) -> i64 {
        let key = l * self.stride + r;
        let cached = self.reg_cache[key];
        if cached != -1 {
            return cached;
        }
        let pl = &self.pref[l - 1];
        let pr = &self.pref[r];
        let mut arr = [0i64; 17];
        let mut m = 0usize;
        for a in 0..self.a_cnt {
            let v = pr[a] - pl[a];
            if v > 0 {
                arr[m] = v;
                m += 1;
            }
        }
        let dc = huff_cost_small(&mut arr, m);
        let res = self.h_dht + ((m as i64) << 3) + dc - (self.base_lb[r] - self.base_lb[l - 1]);
        self.reg_cache[key] = res;
        res
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let n = sc.next_i64() as usize;
    let a_cnt = sc.next_i64() as usize;
    let s_max = sc.next_i64() as usize;
    let h_dht = sc.next_i64();

    let mut pref = vec![[0i64; 16]; n + 1];
    let mut pref_has_nz = vec![false; n + 1];
    let mut base_lb = vec![0i64; n + 1];

    for i in 1..=n {
        let mut arr = [0i64; 17];
        let mut m = 0usize;
        for a in 0..a_cnt {
            let v = sc.next_i64();
            pref[i][a] = pref[i - 1][a] + v;
            if v > 0 {
                arr[m] = v;
                m += 1;
            }
        }
        pref_has_nz[i] = pref_has_nz[i - 1] || m > 0;
        base_lb[i] = base_lb[i - 1] + huff_cost_small(&mut arr, m);
    }

    let stride = n + 1;
    let mut solver = Solver {
        a_cnt,
        h_dht,
        stride,
        pref,
        base_lb,
        reg_cache: vec![-1i64; stride * stride],
    };

    let single_regret = solver.get_regret(1, n);
    let single_cost = single_regret + solver.base_lb[n];
    let k_lim = s_max.min(n);

    if k_lim == 1 || (h_dht > 0 && 2 * h_dht >= single_regret) {
        println!("{} 1 {}\n{}", single_cost, single_cost, n);
        return;
    }

    // Coarse-grid DP + local refinement heuristic for tight R_UB
    let mut r_ub = single_regret;
    if n > 40 {
        let step = (n / 32).max(2);
        let mut pts = Vec::with_capacity(40);
        pts.push(0usize);
        let mut x = step;
        while x < n {
            pts.push(x);
            x += step;
        }
        pts.push(n);
        let p_cnt = pts.len() - 1;

        let mut cdp = vec![vec![INF; p_cnt + 1]; k_lim + 1];
        let mut cpar = vec![vec![0usize; p_cnt + 1]; k_lim + 1];
        cdp[0][0] = 0;
        for s in 1..=k_lim {
            for j in s..=p_cnt {
                let rj = pts[j];
                let mut best = INF;
                let mut bi = 0usize;
                for i in (s - 1)..j {
                    let pi = cdp[s - 1][i];
                    if pi >= best {
                        continue;
                    }
                    let v = pi + solver.get_regret(pts[i] + 1, rj);
                    if v < best {
                        best = v;
                        bi = i;
                    }
                }
                cdp[s][j] = best;
                cpar[s][j] = bi;
            }
        }
        let mut best_ck = 1usize;
        let mut best_cv = cdp[1][p_cnt];
        for s in 2..=k_lim {
            if cdp[s][p_cnt] < best_cv {
                best_cv = cdp[s][p_cnt];
                best_ck = s;
            }
        }
        if best_cv < r_ub {
            r_ub = best_cv;
        }
        if best_ck >= 2 {
            let mut ends = vec![0usize; best_ck];
            let mut cur_p = p_cnt;
            for s in (1..=best_ck).rev() {
                ends[s - 1] = pts[cur_p];
                cur_p = cpar[s][cur_p];
            }
            for _ in 0..2 {
                let mut improved = false;
                for p in 0..(best_ck - 1) {
                    let l_seg = if p > 0 { ends[p - 1] } else { 0 } + 1;
                    let r_seg = ends[p + 1];
                    let e_old = ends[p];
                    let old_pair =
                        solver.get_regret(l_seg, e_old) + solver.get_regret(e_old + 1, r_seg);
                    let mut best_pair = old_pair;
                    let mut best_e = e_old;
                    let w_lo = l_seg.max(e_old.saturating_sub(step));
                    let w_hi = (r_seg - 1).min(e_old + step);
                    for e in w_lo..=w_hi {
                        if e == e_old {
                            continue;
                        }
                        let v = solver.get_regret(l_seg, e) + solver.get_regret(e + 1, r_seg);
                        if v < best_pair {
                            best_pair = v;
                            best_e = e;
                        }
                    }
                    if best_e != e_old {
                        best_cv += best_pair - old_pair;
                        ends[p] = best_e;
                        improved = true;
                    }
                }
                if !improved {
                    break;
                }
            }
            if best_cv < r_ub {
                r_ub = best_cv;
            }
        }
    }

    // Heuristic-Bounded Backward DP with Monotone-Regret Early Break & Suffix-Min Pruning
    let mut dp = vec![vec![INF; n + 2]; k_lim + 1];
    let mut nxt = vec![vec![0usize; n + 2]; k_lim + 1];

    dp[1][1] = single_regret;
    nxt[1][1] = n;
    let lim1 = if r_ub < single_regret {
        r_ub
    } else {
        single_regret - 1
    };
    for l in (2..=n).rev() {
        let hdr_pref = h_dht + if pref_has_nz[l - 1] { 8 } else { 0 };
        let v = solver.get_regret(l, n);
        if v + hdr_pref > lim1 {
            break;
        }
        dp[1][l] = v;
        nxt[1][l] = n;
    }

    let mut best_regret = single_regret;
    let mut best_k = 1usize;
    let mut min_suf = vec![INF; n + 3];
    let mut active_r = Vec::with_capacity(n);

    for s in 2..=k_lim {
        let limit = r_ub.min(best_regret - 1);
        if limit < (s as i64) * h_dht {
            break;
        }

        let max_x = n - (s - 1) + 1;
        let mut ms = INF;
        for x in (2..=max_x).rev() {
            let vx = dp[s - 1][x];
            if vx < ms {
                ms = vx;
            }
            min_suf[x] = ms;
        }
        if ms == INF {
            break;
        }

        active_r.clear();
        let r_thresh = limit - h_dht;
        for r in 1..max_x {
            if dp[s - 1][r + 1] <= r_thresh {
                active_r.push(r);
            }
        }
        if active_r.is_empty() {
            break;
        }

        let l_end = if s == k_lim { 1 } else { max_x - 1 };
        let mut start_idx = 0usize;

        for l in 1..=l_end {
            while start_idx < active_r.len() && active_r[start_idx] < l {
                start_idx += 1;
            }
            if start_idx == active_r.len() {
                break;
            }
            let thresh = if l == 1 {
                limit
            } else {
                let t = limit - h_dht - if pref_has_nz[l - 1] { 8 } else { 0 };
                if t < (s as i64) * h_dht {
                    continue;
                }
                t
            };
            let mut best = thresh + 1;
            let mut br = 0usize;
            for &r in &active_r[start_idx..] {
                let ms_r = min_suf[r + 1];
                if ms_r >= best {
                    break;
                }
                let pv = dp[s - 1][r + 1];
                if pv + h_dht >= best {
                    continue;
                }
                let reg = solver.get_regret(l, r);
                if reg + ms_r >= best {
                    break;
                }
                let cand = reg + pv;
                if cand < best {
                    best = cand;
                    br = r;
                }
            }
            if br != 0 {
                dp[s][l] = best;
                nxt[s][l] = br;
            }
        }

        if dp[s][1] < best_regret {
            best_regret = dp[s][1];
            best_k = s;
            if best_regret < r_ub {
                r_ub = best_regret;
            }
        }
    }

    let min_total_bits = best_regret + solver.base_lb[n];
    let mut out = String::with_capacity(128);
    let _ = writeln!(out, "{} {} {}", min_total_bits, best_k, single_cost);
    let mut l = 1usize;
    for rem in (1..=best_k).rev() {
        let r = nxt[rem][l];
        if rem < best_k {
            out.push(' ');
        }
        let _ = write!(out, "{}", r);
        l = r + 1;
    }
    out.push('\n');
    print!("{}", out);
}
