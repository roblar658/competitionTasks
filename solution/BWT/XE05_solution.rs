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
    let mut start = 0;
    while start < raw.len() && raw[start] <= b' ' {
        start += 1;
    }
    let mut end = raw.len();
    while end > start && raw[end - 1] <= b' ' {
        end -= 1;
    }
    if start >= end {
        return;
    }
    let s = &raw[start..end];
    let n = s.len();

    let mut d = Vec::with_capacity(n * 2);
    d.extend_from_slice(s);
    d.extend_from_slice(s);

    let mut rots: Vec<(&[u8], usize)> = (0..n).map(|k| (&d[k..k + n], k)).collect();
    rots.sort_unstable();

    let mut out = Vec::with_capacity(n + 24);
    let mut primary_idx = 0usize;
    for (pos, &(rot, k)) in rots.iter().enumerate() {
        out.push(rot[n - 1]);
        if k == 0 {
            primary_idx = pos;
        }
    }
    out.push(b'\n');
    push_usize(&mut out, primary_idx);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
