use std::io::{self, Read, Write};

#[inline]
fn hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'A'..=b'F' => b - b'A' + 10,
        b'a'..=b'f' => b - b'a' + 10,
        _ => 0,
    }
}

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
    let len = raw.len();
    let mut pos = 0usize;

    while pos < len && raw[pos] <= b' ' {
        pos += 1;
    }
    let mut m = 0usize;
    while pos < len && raw[pos] > b' ' {
        m = m * 10 + (raw[pos] - b'0') as usize;
        pos += 1;
    }

    let mut out = Vec::with_capacity(m * 4 + 16);
    let mut val: u64 = 0;
    let mut shift: u32 = 0;
    let mut first = true;

    for _ in 0..m {
        while pos < len && raw[pos] <= b' ' {
            pos += 1;
        }
        let mut b: u8 = 0;
        while pos < len && raw[pos] > b' ' {
            b = (b << 4) | hex_nibble(raw[pos]);
            pos += 1;
        }
        if b < 128 {
            if !first {
                out.push(b' ');
            }
            first = false;
            if shift == 0 {
                push_u64(&mut out, b as u64);
            } else {
                push_u64(&mut out, val | ((b as u64) << shift));
                val = 0;
                shift = 0;
            }
        } else {
            val |= ((b & 0x7F) as u64) << shift;
            shift += 7;
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
