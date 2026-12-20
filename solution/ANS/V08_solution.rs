use std::io::{self, Read, Write};

#[derive(Clone, Copy, Default)]
struct SymEntry {
    rcp: u64,
    mf: u64,
    cum: u64,
    xmax: u64,
}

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
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(k_s) = it.next() else { return };
    let k: usize = k_s.parse().unwrap();
    let pb: u32 = it.next().unwrap().parse().unwrap();
    let m: u64 = 1u64 << pb;
    let xm_scale: u64 = 1u64 << (32 - pb);
    const RCP_BASE: u64 = 1u64 << 44;

    // Division-free reciprocal multiplication (matching Python winner V08 cand#2)
    let mut tbl = [SymEntry::default(); 91];
    let mut acc = 0u64;
    for _ in 0..k {
        let ch = it.next().unwrap().as_bytes()[0] as usize;
        let f: u64 = it.next().unwrap().parse().unwrap();
        let rcp = (RCP_BASE + f - 1) / f;
        tbl[ch] = SymEntry {
            rcp,
            mf: m - f,
            cum: acc,
            xmax: xm_scale * f,
        };
        acc += f;
    }
    let msg = it.next().unwrap().as_bytes();

    let mut x: u64 = 65536;
    let mut words: Vec<u16> = Vec::with_capacity(msg.len() / 2);

    for &b in msg.iter().rev() {
        let e = tbl[b as usize];
        if x >= e.xmax {
            words.push((x & 0xFFFF) as u16);
            x >>= 16;
        }
        let q = ((x as u128 * e.rcp as u128) >> 44) as u64;
        x += q * e.mf + e.cum;
    }

    let mut out = Vec::with_capacity(words.len() * 6 + 32);
    push_u64(&mut out, x);
    out.push(b' ');
    push_u64(&mut out, words.len() as u64);
    out.push(b'\n');
    if !words.is_empty() {
        for (idx, &w) in words.iter().rev().enumerate() {
            if idx > 0 {
                out.push(b' ');
            }
            push_u64(&mut out, w as u64);
        }
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
