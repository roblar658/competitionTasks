use std::io::{self, Read};

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut idx = 0usize;
    let len = buf.len();

    let next_u64 = |idx: &mut usize| -> u64 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let mut v = 0u64;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as u64;
            *idx += 1;
        }
        v
    };

    let n = next_u64(&mut idx) as usize;
    let mut xs = Vec::with_capacity(n);
    let mut s0: u128 = 0;
    for _ in 0..n {
        let x = next_u64(&mut idx);
        s0 += x as u128;
        xs.push(x);
    }

    if s0 == 0 {
        println!("0 {}", n);
        return;
    }

    let q = (s0 / (n as u128)) as u64;
    let m = (64 - q.leading_zeros()) as u32;
    let lo = m.saturating_sub(2);
    let hi = m.min(30);

    let mut best_k = lo;
    let mut best_bits = u128::MAX;
    for k in lo..=hi {
        let total = if k == 0 {
            (n as u128) + s0
        } else {
            let mut sum_q: u128 = 0;
            for &x in &xs {
                sum_q += (x >> k) as u128;
            }
            (n as u128) * (1 + k as u128) + sum_q
        };
        if total < best_bits {
            best_bits = total;
            best_k = k;
        }
    }

    println!("{} {}", best_k, best_bits);
}
