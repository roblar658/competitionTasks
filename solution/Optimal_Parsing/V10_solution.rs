use std::io::{self, Read};

#[inline(always)]
fn rle_cost(c: usize) -> u32 {
    if c == 0 {
        0
    } else if c == 1 {
        1
    } else if c < 10 {
        2
    } else if c < 100 {
        3
    } else {
        4
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(k_s) = it.next() else { return };
    let k_max: usize = k_s.parse().unwrap();
    let s = it.next().unwrap().as_bytes();
    let n = s.len();
    let k_lim = k_max.min(n);

    if k_lim == n {
        println!("0");
        return;
    }

    // Occurrence-list backward scan + contiguous-run dominance pruning (matching Python winner V10 cand#2)
    const INF: u32 = 1_000_000;
    let stride = k_lim + 1;
    let mut dp = vec![0u32; (n + 1) * stride];
    let mut pos_by_ch: Vec<Vec<usize>> = vec![Vec::new(); 26];

    for i in 1..=n {
        let ch = (s[i - 1] - b'A') as usize;
        pos_by_ch[ch].push(i - 1);

        let prev_off = (i - 1) * stride;
        let cur_off = i * stride;
        dp[cur_off] = INF;
        for k in 1..=k_lim {
            dp[cur_off + k] = dp[prev_off + k - 1];
        }

        let pos_list = &pos_by_ch[ch];
        let plen = pos_list.len();
        for idx_p in (0..plen).rev() {
            let p = pos_list[idx_p];
            let same = plen - idx_p;
            let diff = (i - 1 - p) - (same - 1);
            if diff > k_lim {
                break;
            }
            let cost = rle_cost(same);
            if idx_p > 0 && pos_list[idx_p - 1] == p - 1 && rle_cost(same + 1) == cost {
                continue;
            }
            let src_off = p * stride;
            for k in diff..=k_lim {
                let cand = dp[src_off + (k - diff)] + cost;
                if cand < dp[cur_off + k] {
                    dp[cur_off + k] = cand;
                }
            }
        }
    }

    println!("{}", dp[n * stride + k_lim]);
}
