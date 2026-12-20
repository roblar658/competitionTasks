use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let d: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let s = it.next().unwrap().as_bytes();
    let n = s.len();

    let leaf_n = 1usize << d;
    let sz = leaf_n << 1;
    let hi_bit = 1usize << (d - 1);
    let mut cnt0 = vec![0usize; sz];
    let mut cnt1 = vec![0usize; sz];

    // O(N) reverse rolling context count on leaves
    let mut ctx = leaf_n;
    for &ch in s {
        if ch == b'0' {
            cnt0[ctx] += 1;
            ctx = leaf_n | ((ctx - leaf_n) >> 1);
        } else {
            cnt1[ctx] += 1;
            ctx = leaf_n | ((ctx - leaf_n) >> 1) | hi_bit;
        }
    }

    // Exact prefix-sum log tables for KT estimator (pure std, O(N))
    let mut lg_half = vec![0.0f64; n + 1];
    let mut lg_int = vec![0.0f64; n + 1];
    for i in 0..n {
        lg_half[i + 1] = lg_half[i] + (i as f64 + 0.5).ln();
        lg_int[i + 1] = lg_int[i] + (i as f64 + 1.0).ln();
    }

    let ln_half = 0.5_f64.ln();
    let mut ln_pw = vec![0.0f64; sz];

    for u in leaf_n..sz {
        let a = cnt0[u];
        let b = cnt1[u];
        if a + b > 0 {
            ln_pw[u] = lg_half[a] + lg_half[b] - lg_int[a + b];
        }
    }

    for u in (1..leaf_n).rev() {
        let l = u << 1;
        let r = l | 1;
        let a = cnt0[l] + cnt0[r];
        let b = cnt1[l] + cnt1[r];
        if a + b > 0 {
            cnt0[u] = a;
            cnt1[u] = b;
            let pe = lg_half[a] + lg_half[b] - lg_int[a + b];
            let ch_sum = ln_pw[l] + ln_pw[r];
            ln_pw[u] = if pe >= ch_sum {
                ln_half + pe + (ch_sum - pe).exp().ln_1p()
            } else {
                ln_half + ch_sum + (pe - ch_sum).exp().ln_1p()
            };
        }
    }

    let mbits = (-1000.0 * ln_pw[1] / 2.0_f64.ln()).round() as i64;
    println!("{}", mbits);
}
