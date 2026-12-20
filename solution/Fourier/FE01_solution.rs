use std::collections::HashMap;
use std::io::{self, Read, Write};

fn parse_i64(tok: &[u8]) -> i64 {
    let mut neg = false;
    let mut i = 0;
    if tok[0] == b'-' {
        neg = true;
        i = 1;
    }
    let mut v: i64 = 0;
    while i < tok.len() {
        v = v * 10 + (tok[i] - b'0') as i64;
        i += 1;
    }
    if neg { -v } else { v }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut it = input.split(|&c| c <= b' ').filter(|s| !s.is_empty());
    let n: i128 = parse_i64(it.next().unwrap()) as i128;

    let mut counts: HashMap<&[u8], i128> = HashMap::with_capacity(1024);
    for tok in it {
        *counts.entry(tok).or_insert(0) += 1;
    }

    let mut s: i128 = 0;
    let mut e: i128 = 0;
    for (tok, c) in counts {
        let v = parse_i64(tok) as i128;
        let vc = v * c;
        s += vc;
        e += v * vc;
    }
    let a = n * e - s * s;
    let out = format!("{} {} {}\n", s, e, a);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
