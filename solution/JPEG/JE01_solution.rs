use std::io::{self, Read, Write};

#[inline(always)]
fn hex_nibble(b: u8) -> u8 {
    if b <= b'9' {
        b - b'0'
    } else {
        b - b'A' + 10
    }
}

#[inline(always)]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0usize;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let len = buf.len();
    let mut pos = 0usize;
    while pos < len && buf[pos] <= b' ' {
        pos += 1;
    }
    let mut n = 0usize;
    while pos < len && buf[pos] >= b'0' && buf[pos] <= b'9' {
        n = n * 10 + (buf[pos] - b'0') as usize;
        pos += 1;
    }
    while pos < len && buf[pos] <= b' ' {
        pos += 1;
    }
    let hex = &buf[pos..pos + 2 * n];
    let end = hex.len();

    let mut segs: Vec<usize> = Vec::with_capacity(128);
    let mut total: usize = 0;
    let mut cur: usize = 0;
    let mut exp: u8 = 0;
    let mut midx: usize = 0;
    let mut err: usize = 0;
    let mut saw_eoi = false;

    let mut i = 0usize;
    while i < end {
        if hex[i] != b'F' || hex[i + 1] != b'F' {
            cur += 1;
            i += 2;
            continue;
        }
        if i + 3 < end && hex[i + 2] == b'0' && hex[i + 3] == b'0' {
            cur += 1;
            i += 4;
            continue;
        }
        i += 2;
        while i < end && hex[i] == b'F' && hex[i + 1] == b'F' {
            i += 2;
        }
        if i >= end {
            break;
        }
        let m = (hex_nibble(hex[i]) << 4) | hex_nibble(hex[i + 1]);
        i += 2;
        midx += 1;
        if (0xD0..=0xD7).contains(&m) {
            segs.push(cur);
            total += cur;
            cur = 0;
            if m - 0xD0 != exp && err == 0 {
                err = midx;
            }
            exp = (exp + 1) & 7;
        } else if m == 0xD9 {
            segs.push(cur);
            total += cur;
            saw_eoi = true;
            break;
        } else if err == 0 {
            err = midx;
        }
    }

    if !saw_eoi {
        segs.push(cur);
        total += cur;
        if err == 0 {
            err = midx + 1;
        }
    }

    let mut out = Vec::with_capacity(segs.len() * 8 + 64);
    push_usize(&mut out, segs.len());
    out.push(b' ');
    push_usize(&mut out, total);
    out.push(b'\n');
    for (idx, &v) in segs.iter().enumerate() {
        if idx > 0 {
            out.push(b' ');
        }
        push_usize(&mut out, v);
    }
    out.push(b'\n');
    if err == 0 {
        out.extend_from_slice(b"OK\n");
    } else {
        out.extend_from_slice(b"ERR ");
        push_usize(&mut out, err);
        out.push(b'\n');
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
