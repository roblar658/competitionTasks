use std::fmt::Write;
use std::io::{self, Read};

const INF: i64 = i64::MAX / 4;

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let b_cnt = sc.next_i64() as usize;
    let r_tot = sc.next_i64() as usize;

    let mut orig_bands: Vec<Vec<(usize, i64)>> = Vec::with_capacity(b_cnt);
    let mut min_bits: Vec<usize> = Vec::with_capacity(b_cnt);
    let mut pareto_bands: Vec<Vec<(usize, i64)>> = Vec::with_capacity(b_cnt);
    let mut min_bits_sum = 0usize;

    for _ in 0..b_cnt {
        let k = sc.next_i64() as usize;
        let mut pts = Vec::with_capacity(k);
        let mut valid = Vec::with_capacity(k);
        for _ in 0..k {
            let bits = sc.next_i64() as usize;
            let dist = sc.next_i64();
            pts.push((bits, dist));
            if bits <= r_tot {
                valid.push((bits, dist));
            }
        }
        if valid.is_empty() {
            println!("IMPOSSIBLE");
            return;
        }
        valid.sort_unstable();
        let mb = valid[0].0;
        min_bits_sum += mb;
        let mut pareto = Vec::with_capacity(valid.len());
        let mut best_d = INF;
        for (bits, dist) in valid {
            if dist < best_d {
                best_d = dist;
                pareto.push((bits - mb, dist));
            }
        }
        orig_bands.push(pts);
        min_bits.push(mb);
        pareto_bands.push(pareto);
    }

    if min_bits_sum > r_tot {
        println!("IMPOSSIBLE");
        return;
    }
    let r_eff = r_tot - min_bits_sum;

    // Backward exact-bits DP on shifted budget 0..=r_eff
    let mut dp: Vec<Vec<i64>> = vec![vec![INF; r_eff + 1]; b_cnt + 1];
    dp[b_cnt][0] = 0;
    let mut cur_max = 0usize;

    for i in (0..b_cnt).rev() {
        let pareto = &pareto_bands[i];
        let max_b = pareto.last().unwrap().0;
        let nxt_max = r_eff.min(cur_max + max_b);
        let d0 = pareto[0].1;

        let (left, right) = dp.split_at_mut(i + 1);
        let nxt = &mut left[i];
        let cur = &right[0];

        for r in 0..=cur_max {
            let v = cur[r];
            if v < INF {
                nxt[r] = v + d0;
            }
        }
        for &(b, d) in &pareto[1..] {
            if b > nxt_max {
                break;
            }
            let lim = cur_max.min(r_eff - b);
            for r in 0..=lim {
                let v = cur[r];
                if v < INF {
                    let cand = v + d;
                    if cand < nxt[r + b] {
                        nxt[r + b] = cand;
                    }
                }
            }
        }
        cur_max = nxt_max;
    }

    let mut best_d = INF;
    let mut best_r = 0usize;
    for r in 0..=cur_max {
        if dp[0][r] < best_d {
            best_d = dp[0][r];
            best_r = r;
        }
    }
    if best_d >= INF {
        println!("IMPOSSIBLE");
        return;
    }

    let mut choices = Vec::with_capacity(b_cnt);
    let mut rem_r = best_r;
    let mut rem_d = best_d;
    for i in 0..b_cnt {
        let mb = min_bits[i];
        let nxt_dp = &dp[i + 1];
        for (j, &(b, d)) in orig_bands[i].iter().enumerate() {
            if b >= mb {
                let sb = b - mb;
                if sb <= rem_r && nxt_dp[rem_r - sb] + d == rem_d {
                    choices.push(j);
                    rem_r -= sb;
                    rem_d -= d;
                    break;
                }
            }
        }
    }

    let mut out = String::new();
    writeln!(out, "{} {}", best_d, best_r + min_bits_sum).unwrap();
    for (i, &c) in choices.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", c).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
