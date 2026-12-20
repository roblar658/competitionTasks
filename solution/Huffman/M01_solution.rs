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
    let mut freqs = Vec::with_capacity(n);
    for _ in 0..n {
        freqs.push(next_u64(&mut idx));
    }
    if n == 1 {
        println!("{}", freqs[0]);
        return;
    }

    freqs.sort_unstable();
    let mut merged: Vec<u128> = Vec::with_capacity(n);
    let mut i = 0usize;
    let mut j = 0usize;
    let mut total: u128 = 0;

    for _ in 0..n - 1 {
        let a = if i < n && (j == merged.len() || (freqs[i] as u128) <= merged[j]) {
            let v = freqs[i] as u128;
            i += 1;
            v
        } else {
            let v = merged[j];
            j += 1;
            v
        };
        let b = if i < n && (j == merged.len() || (freqs[i] as u128) <= merged[j]) {
            let v = freqs[i] as u128;
            i += 1;
            v
        } else {
            let v = merged[j];
            j += 1;
            v
        };
        let s = a + b;
        total += s;
        merged.push(s);
    }

    println!("{}", total);
}
