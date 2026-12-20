use std::io::{self, Read, Write};

#[inline]
fn push_u64(out: &mut Vec<u8>, mut u: u64) {
    let mut tmp = [0u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        tmp[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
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
    let n = s.len();

    let mut out = Vec::with_capacity(n * 2 + 16);
    let mut i = 0usize;
    let mut first = true;
    while i < n {
        if s[i] == b'1' {
            while i < n && s[i] == b'1' {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.push(b'1');
                i += 1;
            }
        } else {
            let start = i;
            while s[i] == b'0' {
                i += 1;
            }
            let zeros = i - start;
            let end = i + zeros + 1;
            let mut val: u64 = 0;
            while i < end {
                val = (val << 1) | (s[i] - b'0') as u64;
                i += 1;
            }
            if !first {
                out.push(b' ');
            }
            first = false;
            push_u64(&mut out, val);
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
