use std::io::{self, Read, Write};

#[inline(always)]
fn next_u64(buf: &[u8], pos: &mut usize) -> u64 {
    let len = buf.len();
    let mut i = *pos;
    while i < len && buf[i] <= b' ' {
        i += 1;
    }
    let mut val = 0u64;
    while i < len {
        let d = buf[i].wrapping_sub(b'0');
        if d > 9 {
            break;
        }
        val = val * 10 + d as u64;
        i += 1;
    }
    *pos = i;
    val
}

#[inline(always)]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
    let mut tmp = [0u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
        if x == 0 {
            break;
        }
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();

    let mut pos = 0;
    while pos < buf.len() && buf[pos] <= b' ' {
        pos += 1;
    }
    if pos >= buf.len() {
        return;
    }

    const T60: u64 = 1u64 << 60;
    let q = next_u64(&buf, &mut pos);
    let mut out = Vec::with_capacity((q as usize) * 28);

    for _ in 0..q {
        let n = next_u64(&buf, &mut pos);
        let mut s = 0u64;
        let mut max_l = 0u64;

        for _ in 0..n {
            let l = next_u64(&buf, &mut pos);
            if l > max_l {
                max_l = l;
            }
            s = s.saturating_add(1u64 << (60 - l));
        }

        if s > T60 {
            out.extend_from_slice(b"UMULIG\n");
        } else if s == T60 {
            out.extend_from_slice(b"KOMPLETT 0\n");
        } else {
            let rem = (T60 - s) >> (60 - max_l);
            out.extend_from_slice(b"GYLDIG ");
            push_u64(&mut out, rem);
            out.push(b'\n');
        }
    }

    io::stdout().lock().write_all(&out).unwrap();
}
