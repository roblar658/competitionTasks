use std::io::{self, Read, Write};

#[inline]
fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut u: u64 = if v < 0 {
        out.push(b'-');
        v.wrapping_neg() as u64
    } else {
        v as u64
    };
    let mut buf = [0u8; 20];
    let mut k = 20;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

#[inline]
fn push_u64(out: &mut Vec<u8>, mut u: u64) {
    if u == 0 {
        out.push(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut k = 20;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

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
    let n = parse_i64(it.next().unwrap()) as usize;
    let t = parse_i64(it.next().unwrap());
    let mode = it.next().unwrap();
    let nt = -t;

    let mut nz: u64 = 0;
    let mut body = Vec::with_capacity(n * 5 + 4);
    if mode == b"HARD" {
        for (i, tok) in it.enumerate() {
            if i > 0 {
                body.push(b' ');
            }
            let v = parse_i64(tok);
            if v >= t || v <= nt {
                if v != 0 {
                    nz += 1;
                }
                body.extend_from_slice(tok);
            } else {
                body.push(b'0');
            }
        }
    } else {
        for (i, tok) in it.enumerate() {
            if i > 0 {
                body.push(b' ');
            }
            let v = parse_i64(tok);
            if v > t {
                nz += 1;
                push_i64(&mut body, v - t);
            } else if v < nt {
                nz += 1;
                push_i64(&mut body, v + t);
            } else {
                body.push(b'0');
            }
        }
    }
    body.push(b'\n');

    let mut hdr = Vec::with_capacity(24);
    push_u64(&mut hdr, nz);
    hdr.push(b'\n');

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(&hdr).unwrap();
    lock.write_all(&body).unwrap();
}
