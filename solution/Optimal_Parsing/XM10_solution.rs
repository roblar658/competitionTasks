use std::collections::VecDeque;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let h: u64 = it.next().unwrap().parse().unwrap();
    let mut x = Vec::with_capacity(n);
    let mut g_min = i64::MAX;
    let mut g_max = i64::MIN;
    for _ in 0..n {
        let v: i64 = it.next().unwrap().parse().unwrap();
        if v < g_min {
            g_min = v;
        }
        if v > g_max {
            g_max = v;
        }
        x.push(v);
    }

    let span = (g_max as i128 - g_min as i128) as u64;
    let span_bits = if span == 0 {
        0usize
    } else {
        (64 - span.leading_zeros()) as usize
    };
    let max_w = span_bits.min(h as usize);

    // Sparse Table RMQ for O(1) range min/max
    let mut st_min: Vec<Vec<i64>> = Vec::new();
    let mut st_max: Vec<Vec<i64>> = Vec::new();
    st_min.push(x.clone());
    st_max.push(x.clone());
    let mut step = 1usize;
    while (step << 1) <= n {
        let prev_mn = st_min.last().unwrap();
        let prev_mx = st_max.last().unwrap();
        let new_len = prev_mn.len() - step;
        let mut next_mn = Vec::with_capacity(new_len);
        let mut next_mx = Vec::with_capacity(new_len);
        for i in 0..new_len {
            next_mn.push(prev_mn[i].min(prev_mn[i + step]));
            next_mx.push(prev_mx[i].max(prev_mx[i + step]));
        }
        st_min.push(next_mn);
        st_max.push(next_mx);
        step <<= 1;
    }

    let mut logs = vec![0usize; n + 1];
    for len in 2..=n {
        logs[len] = (usize::BITS - 1 - len.leading_zeros()) as usize;
    }

    // Packed DP: (bits << 12) | blocks as i64 (key_w(j) = dp[j] - ((j * w) << 12) can be negative!)
    let mut dp = vec![0i64; n + 1];
    let h_shift = (h as i64) << 12;
    let mut run_start = 0usize;
    let mut best_w0 = 0i64;

    let mut left = vec![0usize; max_w + 1];
    let mut lim = vec![0u64; max_w + 1];
    for w in 1..=max_w {
        lim[w] = (1u64 << w) - 1;
    }
    let mut cost_dq: Vec<VecDeque<(usize, i64)>> = vec![VecDeque::new(); max_w + 1];

    for i in 1..=n {
        let j_new = i - 1;
        let dp_j = dp[j_new];

        if i == 1 || x[j_new] != x[j_new - 1] {
            run_start = j_new;
            best_w0 = dp_j;
        } else if dp_j < best_w0 {
            best_w0 = dp_j;
        }
        let mut best = best_w0 + h_shift + 1;

        let mut prev_lw = run_start;
        for w in 1..=max_w {
            let mut lw = left[w];
            let lm = lim[w];
            while lw < j_new {
                let k = logs[i - lw];
                let rmn = st_min[k][lw].min(st_min[k][i - (1 << k)]);
                let rmx = st_max[k][lw].max(st_max[k][i - (1 << k)]);
                let d = (rmx as i128 - rmn as i128) as u64;
                if d <= lm {
                    break;
                }
                lw += 1;
            }
            left[w] = lw;

            let cd = &mut cost_dq[w];
            let key = dp_j - (((j_new as i64) * (w as i64)) << 12);
            while let Some(&(_, back_k)) = cd.back() {
                if back_k >= key {
                    cd.pop_back();
                } else {
                    break;
                }
            }
            cd.push_back((j_new, key));
            while let Some(&(front_j, _)) = cd.front() {
                if front_j < lw {
                    cd.pop_front();
                } else {
                    break;
                }
            }

            if lw < prev_lw {
                let cand = cd.front().unwrap().1 + h_shift + (((i as i64) * (w as i64)) << 12) + 1;
                if cand < best {
                    best = cand;
                }
                prev_lw = lw;
            }
        }
        dp[i] = best;
    }

    let ans = dp[n];
    let out = format!("{} {}\n", ans >> 12, ans & 4095);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
