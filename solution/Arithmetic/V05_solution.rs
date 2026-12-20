use std::io::{self, Read, Write};

const HALF: u64 = 1u64 << 31;
const QTR: u64 = 1u64 << 30;
const THREE_QTR: u64 = 3u64 << 30;
const MASK32: u64 = 0xFFFF_FFFF;
const MASK31: u64 = 0x7FFF_FFFF;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(k_s) = it.next() else { return };
    let k: usize = k_s.parse().unwrap();

    let mut clo = [0u64; 91];
    let mut chi = [0u64; 91];
    let mut acc = 0u64;
    for _ in 0..k {
        let ch = it.next().unwrap().as_bytes()[0] as usize;
        let f: u64 = it.next().unwrap().parse().unwrap();
        clo[ch] = acc;
        acc += f;
        chi[ch] = acc;
    }
    let tot = acc;
    let msg = it.next().unwrap().as_bytes();

    let mut low: u64 = 0;
    let mut high: u64 = MASK32;
    let mut pending: usize = 0;
    let mut out = Vec::with_capacity(msg.len() * 5 + 64);

    for &b in msg {
        let idx = b as usize;
        let rng = high - low + 1;
        high = low + (rng * chi[idx]) / tot - 1;
        low = low + (rng * clo[idx]) / tot;

        // O(1) batch E1/E2 renormalization (matching Python winner V05 cand#1)
        let diff = (low ^ high) as u32;
        if diff < HALF as u32 {
            let sh = diff.leading_zeros(); // 1..=32
            let top = low >> (32 - sh);
            let first = (top >> (sh - 1)) & 1;
            out.push(b'0' + first as u8);
            if pending > 0 {
                let opp = b'0' + (1 - first) as u8;
                out.resize(out.len() + pending, opp);
                pending = 0;
            }
            for bit_i in (0..sh - 1).rev() {
                out.push(b'0' + ((top >> bit_i) & 1) as u8);
            }
            low = (low << sh) & MASK32;
            high = ((high << sh) | ((1u64 << sh) - 1)) & MASK32;
        }

        // O(1) batch E3 renormalization
        if low >= QTR && high < THREE_QTR {
            let e_lo = ((low ^ MASK31) as u32).leading_zeros() - 1;
            let e_hi = ((high - HALF) as u32).leading_zeros() - 1;
            let e = e_lo.min(e_hi);
            pending += e as usize;
            low = (low << e) & MASK31;
            high = HALF | (((high << e) | ((1u64 << e) - 1)) & MASK31);
        }
    }

    pending += 1;
    if low < QTR {
        out.push(b'0');
        out.resize(out.len() + pending, b'1');
    } else {
        out.push(b'1');
        out.resize(out.len() + pending, b'0');
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
