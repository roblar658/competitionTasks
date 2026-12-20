use std::io::{self, Read, Write};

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

    let mut out = Vec::with_capacity(100_005);
    let mut count = 0usize;
    for &b in s {
        if b.is_ascii_digit() {
            count = count * 10 + (b - b'0') as usize;
        } else {
            out.resize(out.len() + count, b);
            count = 0;
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
