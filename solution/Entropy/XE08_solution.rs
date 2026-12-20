use std::io::{self, Read, Write};

#[inline(always)]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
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
    let n = s.len() as u64;
    let n1 = n - 1;

    let mut freq = [0u64; 26];
    for &b in s {
        freq[(b - b'A') as usize] += 1;
    }

    let mut total_cost = 0u64;
    let mut rows = Vec::with_capacity(26);
    for c in 0..26 {
        let f = freq[c];
        if f > 0 {
            let bits = (64 - (n1 / f).leading_zeros()) as u64;
            total_cost += f * bits;
            rows.push((b'A' + c as u8, f, bits));
        }
    }

    let mut out = Vec::with_capacity(rows.len() * 16 + 32);
    push_u64(&mut out, total_cost);
    out.push(b' ');
    push_u64(&mut out, rows.len() as u64);
    out.push(b'\n');
    for &(ch, f, bits) in &rows {
        out.push(ch);
        out.push(b' ');
        push_u64(&mut out, f);
        out.push(b' ');
        push_u64(&mut out, bits);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
