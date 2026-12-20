use std::io::{self, Read, Write};

#[inline]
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
    let len = raw.len();
    let mut pos = 0usize;

    while pos < len && raw[pos] <= b' ' {
        pos += 1;
    }
    let mut n = 0usize;
    while pos < len && raw[pos] > b' ' {
        n = n * 10 + (raw[pos] - b'0') as usize;
        pos += 1;
    }

    let mut out = Vec::with_capacity(raw.len() + 16);
    let mut zr = 0usize;
    let mut first = true;

    for _ in 0..n {
        while pos < len && raw[pos] <= b' ' {
            pos += 1;
        }
        let start = pos;
        while pos < len && raw[pos] > b' ' {
            pos += 1;
        }
        let tok = &raw[start..pos];
        if tok == b"0" {
            zr += 1;
        } else {
            if zr > 0 {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.push(b'Z');
                push_usize(&mut out, zr);
                zr = 0;
            }
            if !first {
                out.push(b' ');
            }
            first = false;
            out.extend_from_slice(tok);
        }
    }
    if zr > 0 {
        if !first {
            out.push(b' ');
        }
        out.push(b'Z');
        push_usize(&mut out, zr);
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
