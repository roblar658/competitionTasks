use std::io::{self, Read, Write};

fn push_u32(out: &mut Vec<u8>, mut v: u32) {
    let mut tmp = [0u8; 10];
    let mut k = 0usize;
    if v == 0 {
        out.push(b'0');
        return;
    }
    while v > 0 {
        tmp[k] = b'0' + (v % 10) as u8;
        v /= 10;
        k += 1;
    }
    while k > 0 {
        k -= 1;
        out.push(tmp[k]);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let s = std::str::from_utf8(&input).unwrap().trim().as_bytes();

    const CAP: usize = 1 << 17;
    const MASK: usize = CAP - 1;
    let mut table = vec![0u64; CAP];
    let mut next_code: u32 = 128;
    let mut code: u32 = s[0] as u32;
    let mut out = Vec::with_capacity(s.len() * 4);
    let mut first = true;

    for &b in &s[1..] {
        let key: u32 = (code << 7) | (b as u32);
        let mut slot = ((key.wrapping_mul(2654435761)) as usize >> 15) & MASK;
        let mut found = 0u32;
        loop {
            let entry = table[slot];
            if entry == 0 {
                break;
            }
            if (entry >> 32) as u32 == key {
                found = entry as u32;
                break;
            }
            slot = (slot + 1) & MASK;
        }
        if found != 0 {
            code = found;
        } else {
            if !first {
                out.push(b' ');
            }
            first = false;
            push_u32(&mut out, code);
            table[slot] = ((key as u64) << 32) | (next_code as u64);
            next_code += 1;
            code = b as u32;
        }
    }

    if !first {
        out.push(b' ');
    }
    push_u32(&mut out, code);
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
