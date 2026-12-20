use std::io::{self, Read};

fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    let m = needle.len();
    if m > hay.len() {
        return None;
    }
    let first = needle[0];
    let last = needle[m - 1];
    let limit = hay.len() - m;
    for i in 0..=limit {
        if hay[i] == first && hay[i + m - 1] == last && &hay[i..i + m] == needle {
            return Some(i);
        }
    }
    None
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(w_s) = it.next() else { return };
    let w: usize = w_s.parse().unwrap();
    let max_l_lim: usize = it.next().unwrap().parse().unwrap();
    let c_lit: i64 = it.next().unwrap().parse().unwrap();
    let c_match: i64 = it.next().unwrap().parse().unwrap();
    let s = it.next().unwrap().as_bytes();
    let n = s.len();

    if c_match >= (max_l_lim as i64) * c_lit || n < 3 {
        println!("{}", (n as i64) * c_lit);
        return;
    }

    // Kasai-property longest-match computation + backward DP (matching Python winner V01 cand#3)
    let mut best_arr = vec![0usize; n];
    let mut best = 0usize;
    for i in 1..n - 1 {
        let max_l = max_l_lim.min(n - i);
        best = if best > 2 { best - 1 } else { 0 };
        let mut pos = i.saturating_sub(w);
        let mut try_len = if best >= 2 { best + 1 } else { 2 };

        while try_len <= max_l {
            let end = i + try_len - 1;
            if pos + try_len > end {
                break;
            }
            if let Some(rel) = find_sub(&s[pos..end], &s[i..i + try_len]) {
                pos += rel;
                while try_len < max_l && s[pos + try_len] == s[i + try_len] {
                    try_len += 1;
                }
                best = try_len;
                try_len += 1;
                pos += 1;
            } else {
                break;
            }
        }
        best_arr[i] = best;
    }

    let mut dp = vec![0i64; n + 1];
    for i in (0..n).rev() {
        let mut res = c_lit + dp[i + 1];
        let b = best_arr[i];
        if b >= 2 {
            let mut m_min = i64::MAX;
            for &v in &dp[i + 2..=i + b] {
                if v < m_min {
                    m_min = v;
                }
            }
            let cand = c_match + m_min;
            if cand < res {
                res = cand;
            }
        }
        dp[i] = res;
    }

    println!("{}", dp[0]);
}
