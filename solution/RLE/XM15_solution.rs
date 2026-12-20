use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let b_len: usize = it.next().unwrap().parse().unwrap();
    let mut enc = Vec::with_capacity(b_len);
    for _ in 0..b_len {
        enc.push(it.next().unwrap().parse::<u8>().unwrap());
    }

    let mut decoded = Vec::with_capacity(b_len * 2);
    let mut i = 0usize;
    while i < b_len {
        let b = enc[i];
        i += 1;
        if b <= 127 {
            let cnt = (b as usize) + 1;
            decoded.extend_from_slice(&enc[i..i + cnt]);
            i += cnt;
        } else if b >= 129 {
            let cnt = 257 - (b as usize);
            let val = enc[i];
            i += 1;
            decoded.resize(decoded.len() + cnt, val);
        }
    }

    let mut out = String::with_capacity(decoded.len() * 4 + 24);
    let _ = writeln!(out, "{}", decoded.len());
    for (idx, &v) in decoded.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
