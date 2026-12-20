use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(w_s) = it.next() else { return };
    let w: usize = w_s.parse().unwrap();
    let b_off: u64 = it.next().unwrap().parse().unwrap();
    let b_len: u64 = it.next().unwrap().parse().unwrap();
    let s = it.next().unwrap().as_bytes();
    let n = s.len();

    let match_bits = 1 + b_off + b_len;
    let min_mlen = (((match_bits + 8) / 9) as usize).max(3);
    if min_mlen > 18 || n <= min_mlen {
        println!("{} {}", 9 * (n as u64), n);
        return;
    }

    // 3-byte trigram hash-chain (5-bit mask -> 32768 buckets) + backward DP (matching Python winner V15 cand#3)
    let mut head = vec![-1i32; 32768];
    let mut prev = vec![-1i32; n];
    let mut best_arr = vec![0usize; n];

    for i in 0..n - 2 {
        let code = (((s[i] & 31) as usize) << 10)
            | (((s[i + 1] & 31) as usize) << 5)
            | ((s[i + 2] & 31) as usize);
        let win_start = i.saturating_sub(w) as i32;
        let max_l = 18usize.min(n - i);
        let mut best = 0usize;
        let mut p = head[code];
        while p >= win_start {
            let pu = p as usize;
            if s[pu] == s[i] && s[pu + 1] == s[i + 1] && s[pu + 2] == s[i + 2] {
                if best < 3 || (s[pu + best] == s[i + best] && s[pu + 3..pu + best] == s[i + 3..i + best]) {
                    let mut ml = best.max(3);
                    while ml < max_l && s[pu + ml] == s[i + ml] {
                        ml += 1;
                    }
                    if ml > best {
                        best = ml;
                        if best == max_l {
                            break;
                        }
                    }
                }
            }
            p = prev[pu];
        }
        best_arr[i] = best;
        prev[i] = head[code];
        head[code] = i as i32;
    }

    // Pack (bits << 13) | tokens into single u64
    let lit_step: u64 = (9u64 << 13) | 1;
    let match_step: u64 = (match_bits << 13) | 1;
    let mut dp = vec![0u64; n + 1];

    for i in (0..n).rev() {
        let mut res = lit_step + dp[i + 1];
        let b = best_arr[i];
        if b >= min_mlen {
            let mut m_min = u64::MAX;
            for &v in &dp[i + min_mlen..=i + b] {
                if v < m_min {
                    m_min = v;
                }
            }
            let cand = match_step + m_min;
            if cand < res {
                res = cand;
            }
        }
        dp[i] = res;
    }

    let ans = dp[0];
    println!("{} {}", ans >> 13, ans & 8191);
}
