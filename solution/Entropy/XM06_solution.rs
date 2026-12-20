use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim().as_bytes();
    let n = s.len();

    let mut cnt = [0u64; 26];
    let mut pair = [0u64; 26 * 26];

    let mut prev = (s[0] - b'A') as usize;
    cnt[prev] += 1;
    for &b in &s[1..] {
        let cur = (b - b'A') as usize;
        cnt[cur] += 1;
        pair[prev * 26 + cur] += 1;
        prev = cur;
    }

    let nf = n as f64;
    let mut sum_c = 0.0f64;
    for &c in &cnt {
        if c > 0 {
            let cf = c as f64;
            sum_c += cf * cf.log2();
        }
    }
    let h0 = nf.log2() - sum_c / nf;

    let mut sum_r = 0.0f64;
    for a in 0..26 {
        let r = cnt[a] - u64::from(a == prev);
        if r > 0 {
            let rf = r as f64;
            sum_r += rf * rf.log2();
        }
    }
    let mut sum_p = 0.0f64;
    for &c in &pair {
        if c > 0 {
            let cf = c as f64;
            sum_p += cf * cf.log2();
        }
    }
    let h1 = (sum_r - sum_p) / ((n - 1) as f64);

    let a = (1000.0 * h0).round() as i64;
    let b = (1000.0 * h1).round() as i64;
    let d = (1000.0 * (h0 - h1)).round() as i64;
    let out = format!("{} {} {}\n", a, b, d);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
