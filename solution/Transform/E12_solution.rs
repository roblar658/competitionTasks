use std::io::{self, Read, Write};

const NUMS: [&[u8]; 26] = [
    b"0", b"1", b"2", b"3", b"4", b"5", b"6", b"7", b"8", b"9",
    b"10", b"11", b"12", b"13", b"14", b"15", b"16", b"17", b"18", b"19",
    b"20", b"21", b"22", b"23", b"24", b"25",
];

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

    let mut alpha = [0u8; 26];
    for i in 0..26 {
        alpha[i] = b'a' + i as u8;
    }

    let mut out = Vec::with_capacity(s.len() * 3 + 1);
    for (idx, &c) in s.iter().enumerate() {
        if idx > 0 {
            out.push(b' ');
        }
        if c == alpha[0] {
            out.push(b'0');
        } else {
            let mut pos = 1usize;
            while alpha[pos] != c {
                pos += 1;
            }
            out.extend_from_slice(NUMS[pos]);
            alpha.copy_within(0..pos, 1);
            alpha[0] = c;
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
