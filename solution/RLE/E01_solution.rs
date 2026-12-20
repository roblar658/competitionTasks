use std::io::{self, Read, Write};

fn push_usize(out: &mut Vec<u8>, mut v: usize) {
    let mut tmp = [0u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        tmp[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut l = 0;
    let mut r = raw.len();
    while l < r && raw[l].is_ascii_whitespace() {
        l += 1;
    }
    while r > l && raw[r - 1].is_ascii_whitespace() {
        r -= 1;
    }
    let s = &raw[l..r];
    if s.is_empty() {
        io::stdout().write_all(b"\n").unwrap();
        return;
    }

    let mut out = Vec::with_capacity(s.len() * 2 + 1);
    let mut start = 0usize;
    let mut prev = s[0];
    for i in 1..s.len() {
        let ch = s[i];
        if ch != prev {
            push_usize(&mut out, i - start);
            out.push(prev);
            start = i;
            prev = ch;
        }
    }
    push_usize(&mut out, s.len() - start);
    out.push(prev);
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
