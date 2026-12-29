use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0u64;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&input);

    let t_cnt = sc.next_u64() as usize;
    let s_sup = sc.next_u64() as usize;
    let r_max = sc.next_u64() as usize;
    let r_0 = sc.next_u64() as usize;

    let mut orig_choices: Vec<Vec<(usize, u64)>> = Vec::with_capacity(t_cnt);
    let mut dp_choices: Vec<Vec<(usize, u64)>> = Vec::with_capacity(t_cnt);
    let mut lo_r = vec![0usize; t_cnt + 1];
    let mut hi_r = vec![0usize; t_cnt + 1];
    lo_r[0] = r_0;
    hi_r[0] = r_0;

    let mut feas_buf: Vec<(u64, usize)> = Vec::with_capacity(12);
    for t in 0..t_cnt {
        let k = sc.next_u64() as usize;
        let mut ch = Vec::with_capacity(k);
        let lim = hi_r[t] + s_sup;
        let mut min_c = usize::MAX;
        let mut max_feas_c: Option<usize> = None;
        feas_buf.clear();
        for _ in 0..k {
            let c = sc.next_u64() as usize;
            let d = sc.next_u64();
            ch.push((c, d));
            if c < min_c {
                min_c = c;
            }
            if c <= lim {
                max_feas_c = Some(match max_feas_c {
                    Some(prev) => prev.max(c),
                    None => c,
                });
                feas_buf.push((d, c));
            }
        }
        orig_choices.push(ch);

        let Some(mfc) = max_feas_c else {
            let mut out = io::BufWriter::new(io::stdout().lock());
            writeln!(out, "-1 -1").unwrap();
            return;
        };

        let nhi = (hi_r[t] + s_sup - min_c).min(r_max);
        let nlo = (lo_r[t] + s_sup).saturating_sub(mfc).min(r_max);
        lo_r[t + 1] = nlo;
        hi_r[t + 1] = nhi;

        // Pareto frontier: ascending distortion, strictly descending cost
        feas_buf.sort_unstable();
        let mut pareto = Vec::with_capacity(feas_buf.len());
        let mut best_c = usize::MAX;
        for &(d, c) in &feas_buf {
            if c < best_c {
                best_c = c;
                pareto.push((c, d << 9));
            }
        }
        dp_choices.push(pareto);
    }

    const INF: u64 = 1u64 << 60;
    let stride = r_max + 1;
    let mut dp = vec![INF; (t_cnt + 1) * stride];

    // Base row t = T: packed (0 << 9) | (R_max - r)
    let base_off = t_cnt * stride;
    for r in 0..=r_max {
        dp[base_off + r] = (r_max - r) as u64;
    }

    for t in (0..t_cnt).rev() {
        let (left, right) = dp.split_at_mut((t + 1) * stride);
        let cur = &mut left[t * stride..(t + 1) * stride];
        let nxt = &right[0..stride];

        let lo_t = lo_r[t];
        let hi_t = hi_r[t];
        let nxt_max = nxt[r_max];
        let nxt_hi = nxt[hi_r[t + 1]];

        let mut first = true;
        for &(c, d_sh) in &dp_choices[t] {
            let r_start = if c > s_sup { (c - s_sup).max(lo_t) } else { lo_t };
            if r_start > hi_t {
                continue;
            }
            let r_cap_i = r_max as isize + c as isize - s_sup as isize;

            if first {
                first = false;
                if r_cap_i > hi_t as isize {
                    for r in r_start..=hi_t {
                        let rn = r + s_sup - c;
                        cur[r] = (nxt[rn] + d_sh).min(INF);
                    }
                } else if r_cap_i <= r_start as isize {
                    let ov = (nxt_max + d_sh).min(INF);
                    for r in r_start..=hi_t {
                        cur[r] = ov;
                    }
                } else {
                    let r_cap = r_cap_i as usize;
                    for r in r_start..r_cap {
                        let rn = r + s_sup - c;
                        cur[r] = (nxt[rn] + d_sh).min(INF);
                    }
                    let ov = (nxt_max + d_sh).min(INF);
                    for r in r_cap..=hi_t {
                        cur[r] = ov;
                    }
                }
                continue;
            }

            let lb = nxt_hi + d_sh;
            if lb >= cur[r_start] {
                continue;
            }
            let mut r_end = hi_t;
            if lb >= cur[r_end] {
                let mut lo_b = r_start;
                let mut hi_b = r_end;
                while lo_b < hi_b {
                    let mid = (lo_b + hi_b + 1) >> 1;
                    if cur[mid] > lb {
                        lo_b = mid;
                    } else {
                        hi_b = mid - 1;
                    }
                }
                r_end = lo_b;
            }

            if r_cap_i > r_end as isize {
                for r in r_start..=r_end {
                    let rn = r + s_sup - c;
                    let cand = nxt[rn] + d_sh;
                    if cand < cur[r] {
                        cur[r] = cand;
                    }
                }
            } else if r_cap_i <= r_start as isize {
                let ov = nxt_max + d_sh;
                for r in r_start..=r_end {
                    if ov < cur[r] {
                        cur[r] = ov;
                    }
                }
            } else {
                let r_cap = r_cap_i as usize;
                for r in r_start..r_cap {
                    let rn = r + s_sup - c;
                    let cand = nxt[rn] + d_sh;
                    if cand < cur[r] {
                        cur[r] = cand;
                    }
                }
                let ov = nxt_max + d_sh;
                for r in r_cap..=r_end {
                    if ov < cur[r] {
                        cur[r] = ov;
                    }
                }
            }
        }
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    let ans = dp[r_0];
    if ans >= INF {
        writeln!(out, "-1 -1").unwrap();
        return;
    }

    let min_dist = ans >> 9;
    let final_res = r_max - (ans & 511) as usize;

    let mut seq = vec![0usize; t_cnt];
    let mut r = r_0;
    for t in 0..t_cnt {
        let target = dp[t * stride + r];
        let nxt_off = (t + 1) * stride;
        let r_plus_s = r + s_sup;
        for (j, &(c, d)) in orig_choices[t].iter().enumerate() {
            if c <= r_plus_s {
                let rn = (r_plus_s - c).min(r_max);
                if dp[nxt_off + rn] + (d << 9) == target {
                    seq[t] = j;
                    r = rn;
                    break;
                }
            }
        }
    }

    writeln!(out, "{} {}", min_dist, final_res).unwrap();
    for t in 0..t_cnt {
        if t > 0 {
            write!(out, " ").unwrap();
        }
        write!(out, "{}", seq[t]).unwrap();
    }
    writeln!(out).unwrap();
}
