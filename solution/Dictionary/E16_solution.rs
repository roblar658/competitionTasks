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

    let mut counts = [0usize; 676];
    let mut prev = (s[0] - b'A') as usize;
    for &b in &s[1..] {
        let cur = (b - b'A') as usize;
        counts[prev * 26 + cur] += 1;
        prev = cur;
    }

    let mut best_c = 0usize;
    let mut best_idx = 0usize;
    for (idx, &c) in counts.iter().enumerate() {
        if c > best_c {
            best_c = c;
            best_idx = idx;
        }
    }
    let a = (b'A' + (best_idx / 26) as u8) as char;
    let b = (b'A' + (best_idx % 26) as u8) as char;

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{}{} {}", a, b, best_c).unwrap();
}
