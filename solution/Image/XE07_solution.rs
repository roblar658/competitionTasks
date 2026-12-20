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
    let mut pos = 0usize;
    while pos < raw.len() && raw[pos] <= b' ' {
        pos += 1;
    }
    if pos >= raw.len() {
        return;
    }
    let mode_start = pos;
    while pos < raw.len() && raw[pos] > b' ' {
        pos += 1;
    }
    let is_enc = &raw[mode_start..pos] == b"ENC";

    while pos < raw.len() && raw[pos] <= b' ' {
        pos += 1;
    }

    if is_enc {
        let mut end = raw.len();
        while end > pos && raw[end - 1] <= b' ' {
            end -= 1;
        }
        let s = &raw[pos..end];
        let mut out = Vec::with_capacity(s.len() * 2 + 4);
        let mut first = true;
        if s[0] == b'1' {
            out.push(b'0');
            first = false;
        }
        let mut i = 0usize;
        let n = s.len();
        while i < n {
            let cur = s[i];
            let start = i;
            i += 1;
            while i < n && s[i] == cur {
                i += 1;
            }
            if !first {
                out.push(b' ');
            }
            first = false;
            push_usize(&mut out, i - start);
        }
        out.push(b'\n');
        io::stdout().lock().write_all(&out).unwrap();
    } else {
        let mut out = Vec::with_capacity(50_004);
        let mut ch = b'0';
        while pos < raw.len() {
            while pos < raw.len() && raw[pos] <= b' ' {
                pos += 1;
            }
            if pos >= raw.len() {
                break;
            }
            let mut cnt = 0usize;
            while pos < raw.len() && raw[pos] > b' ' {
                cnt = cnt * 10 + (raw[pos] - b'0') as usize;
                pos += 1;
            }
            out.resize(out.len() + cnt, ch);
            ch ^= 1;
        }
        out.push(b'\n');
        io::stdout().lock().write_all(&out).unwrap();
    }
}
