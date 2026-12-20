use std::io::{self, Read, Write};

#[inline(always)]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 20;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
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
    if pos >= len {
        return;
    }
    let mut n = 0usize;
    while pos < len && raw[pos] > b' ' {
        n = n * 10 + (raw[pos] - b'0') as usize;
        pos += 1;
    }
    while pos < len && raw[pos] != b'\n' {
        pos += 1;
    }

    let num_flags = (n + 7) >> 3;
    let mut flags = Vec::with_capacity(num_flags);
    let mut num_m = 0usize;
    let mut rem = n;

    while rem > 0 {
        let grp = rem.min(8);
        let mut val = 0u8;
        let mut bit = 1u8;
        for _ in 0..grp {
            while pos < len && raw[pos] <= b' ' {
                pos += 1;
            }
            if raw[pos] == b'M' {
                val |= bit;
                num_m += 1;
            }
            bit <<= 1;
            while pos < len && raw[pos] != b'\n' {
                pos += 1;
            }
        }
        flags.push(val);
        rem -= grp;
    }

    let total = num_flags + n + num_m;
    let mut out = Vec::with_capacity(num_flags * 4 + 24);
    push_usize(&mut out, total);
    out.push(b'\n');
    for (i, &f) in flags.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_usize(&mut out, f as usize);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
