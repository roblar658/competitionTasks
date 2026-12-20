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

    // O(N) counting sort builds the exact stable permutation `perm` of 0..n by s[i]
    let mut counts = [0usize; 26];
    for &b in s {
        counts[(b - b'A') as usize] += 1;
    }

    let mut pos = [0usize; 26];
    let mut acc = 0usize;
    for c in 0..26 {
        pos[c] = acc;
        acc += counts[c];
    }

    let mut perm = vec![0usize; n];
    for (l_idx, &b) in s.iter().enumerate() {
        let ci = (b - b'A') as usize;
        perm[pos[ci]] = l_idx;
        pos[ci] += 1;
    }

    let mut lf = vec![0usize; n];
    for (f_idx, &l_idx) in perm.iter().enumerate() {
        lf[l_idx] = f_idx;
    }

    let mut out = Vec::with_capacity(n * 7 + 4);
    for (c, &cnt) in counts.iter().enumerate() {
        out.resize(out.len() + cnt, b'A' + c as u8);
    }
    out.push(b'\n');
    for (i, &v) in lf.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_usize(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
