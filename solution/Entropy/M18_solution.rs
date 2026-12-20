use std::io::{self, Read};

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let s = std::str::from_utf8(&input).unwrap().trim().as_bytes();
    let n = s.len() as f64;

    let mut cnt = [0u64; 256];
    for &b in s {
        cnt[b as usize] += 1;
    }

    let inv_n = 1.0 / n;
    let mut h = 0.0f64;
    for &c in &cnt {
        if c > 0 {
            let p = (c as f64) * inv_n;
            h -= p * p.log2();
        }
    }
    if h.abs() < 1e-12 {
        h = 0.0;
    }

    println!("{:.4} {:.4}", h, h * n);
}
