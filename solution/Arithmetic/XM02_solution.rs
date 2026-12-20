use std::io::{self, Read, Write};

const HALF: u64 = 0x8000_0000;
const Q1: u64 = 0x4000_0000;
const MASK32: u64 = 0xFFFF_FFFF;
const MASK31: u64 = 0x7FFF_FFFF;
const RESCALE: u64 = 16_384;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let k: usize = it.next().unwrap().parse().unwrap();
    let msg = it.next().unwrap().as_bytes();

    let mut freq = [1u64; 26];
    let mut total = k as u64;
    let mut low: u64 = 0;
    let mut high: u64 = MASK32;
    let mut pending: usize = 0;
    let mut bits: Vec<u8> = Vec::with_capacity(msg.len() * 5 + 64);

    for &ch in msg {
        let s = (ch - b'A') as usize;
        let mut cum_lo = 0u64;
        for f in &freq[..s] {
            cum_lo += *f;
        }
        let fs = freq[s];
        let range = high - low + 1;
        high = low + (range * (cum_lo + fs)) / total - 1;
        low = low + (range * cum_lo) / total;

        // O(1) batch E1/E2 renormalization
        let xor = (low ^ high) as u32;
        if xor < (HALF as u32) {
            let sh = xor.leading_zeros();
            let b0 = (low >> 31) as u8;
            bits.push(b'0' + b0);
            if pending > 0 {
                let opp = b'1' - b0;
                bits.resize(bits.len() + pending, opp);
                pending = 0;
            }
            if sh > 1 {
                for bit_pos in (32 - sh..31).rev() {
                    bits.push(b'0' + (((low >> bit_pos) & 1) as u8));
                }
            }
            low = (low << sh) & MASK32;
            high = ((high << sh) | ((1u64 << sh) - 1)) & MASK32;
        }

        // O(1) batch E3 underflow
        let e3 = ((!low | high) & MASK31) as u32;
        if e3 < (Q1 as u32) {
            let m = e3.leading_zeros() - 1;
            pending += m as usize;
            low = (low << m) & MASK31;
            high = ((high << m) | ((1u64 << m) - 1) | HALF) & MASK32;
        }

        freq[s] = fs + 1;
        total += 1;
        if total == RESCALE {
            total = 0;
            for f in &mut freq[..k] {
                *f = (*f + 1) >> 1;
                total += *f;
            }
        }
    }

    pending += 1;
    if low < Q1 {
        bits.push(b'0');
        bits.resize(bits.len() + pending, b'1');
    } else {
        bits.push(b'1');
        bits.resize(bits.len() + pending, b'0');
    }

    let mut out = Vec::with_capacity(bits.len() + 32);
    let hdr = format!("{}\n", bits.len());
    out.extend_from_slice(hdr.as_bytes());
    out.extend_from_slice(&bits);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
