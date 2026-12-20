use std::io::{self, Read, Write};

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

    let total = n * n;
    let mut tokens: Vec<&[u8]> = Vec::with_capacity(total);
    for _ in 0..total {
        while pos < len && raw[pos] <= b' ' {
            pos += 1;
        }
        let start = pos;
        while pos < len && raw[pos] > b' ' {
            pos += 1;
        }
        tokens.push(&raw[start..pos]);
    }

    let mut out = Vec::with_capacity(raw.len() + 16);
    if n == 1 {
        out.extend_from_slice(tokens[0]);
        out.push(b'\n');
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        handle.write_all(&out).unwrap();
        return;
    }

    let step = n - 1;
    let mut first = true;
    for s in 0..(2 * n - 1) {
        if (s & 1) == 0 {
            let r0 = s.min(step);
            let c1 = s.min(step);
            let r1 = s - c1;
            let count = r0 - r1 + 1;
            let mut idx = r0 * step + s;
            for k in 0..count {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.extend_from_slice(tokens[idx]);
                if k + 1 < count {
                    idx -= step;
                }
            }
        } else {
            let c0 = s.min(step);
            let r0 = s - c0;
            let r1 = s.min(step);
            let count = r1 - r0 + 1;
            let mut idx = r0 * step + s;
            for k in 0..count {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.extend_from_slice(tokens[idx]);
                if k + 1 < count {
                    idx += step;
                }
            }
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
