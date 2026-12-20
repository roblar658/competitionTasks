use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let mode = it.next().unwrap();

    let mut fib = Vec::with_capacity(64);
    fib.push(1u64);
    fib.push(2u64);
    while *fib.last().unwrap() <= 1_000_000_000_000u64 {
        let len = fib.len();
        fib.push(fib[len - 1] + fib[len - 2]);
    }

    if mode == "ENC" {
        let n: usize = it.next().unwrap().parse().unwrap();
        let mut out = Vec::with_capacity(n * 16 + 16);
        let mut buf = [b'0'; 64];
        for _ in 0..n {
            let mut x: u64 = it.next().unwrap().parse().unwrap();
            let m = fib.partition_point(|&v| v <= x) - 1;
            buf[..=m].fill(b'0');
            buf[m] = b'1';
            buf[m + 1] = b'1';
            x -= fib[m];
            let mut hi = m.saturating_sub(1);
            while x > 0 {
                let j = fib[..hi].partition_point(|&v| v <= x) - 1;
                buf[j] = b'1';
                x -= fib[j];
                hi = j.saturating_sub(1);
            }
            out.extend_from_slice(&buf[..m + 2]);
        }
        out.push(b'\n');
        io::stdout().lock().write_all(&out).unwrap();
    } else {
        let bits = it.next().unwrap().as_bytes();
        let mut vals = Vec::with_capacity(bits.len() / 3 + 1);
        let mut j = 0usize;
        let mut val = 0u64;
        let mut prev_one = false;
        for &b in bits {
            if b == b'1' {
                if prev_one {
                    vals.push(val);
                    j = 0;
                    val = 0;
                    prev_one = false;
                } else {
                    val += fib[j];
                    prev_one = true;
                    j += 1;
                }
            } else {
                prev_one = false;
                j += 1;
            }
        }
        let mut out = String::with_capacity(vals.len() * 8 + 32);
        let _ = writeln!(out, "{}", vals.len());
        for (i, &v) in vals.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            let _ = write!(out, "{}", v);
        }
        out.push('\n');
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
    }
}
