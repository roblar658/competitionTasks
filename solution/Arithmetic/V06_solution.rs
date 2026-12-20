use std::io::{self, Read, Write};

const HALF: u64 = 1u64 << 31;
const QTR: u64 = 1u64 << 30;
const THREE_QTR: u64 = 3u64 << 30;
const MASK32: u64 = 0xFFFF_FFFF;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(k_s) = it.next() else { return };
    let k: usize = k_s.parse().unwrap();
    let n: usize = it.next().unwrap().parse().unwrap();

    let mut syms = vec![0u8; k];
    let mut clo = vec![0u64; k];
    let mut chi = vec![0u64; k];
    let mut lut = Vec::with_capacity(100_005);
    let mut acc = 0u64;
    for i in 0..k {
        syms[i] = it.next().unwrap().as_bytes()[0];
        let f: u64 = it.next().unwrap().parse().unwrap();
        clo[i] = acc;
        acc += f;
        chi[i] = acc;
        lut.resize(acc as usize, i as u8);
    }
    let tot = acc;
    let bits = it.next().unwrap().as_bytes();
    let blen = bits.len();
    let mut bpos = 0usize;

    let mut next_bit = || -> u64 {
        if bpos < blen {
            let v = u64::from(bits[bpos] == b'1');
            bpos += 1;
            v
        } else {
            0
        }
    };

    let mut value: u64 = 0;
    for _ in 0..32 {
        value = (value << 1) | next_bit();
    }

    let mut low: u64 = 0;
    let mut high: u64 = MASK32;
    let mut out = Vec::with_capacity(n + 1);

    for _ in 0..n {
        let rng = high - low + 1;
        let scaled = ((value - low + 1) * tot - 1) / rng;
        let s = lut[scaled as usize] as usize;
        out.push(syms[s]);
        high = low + (rng * chi[s]) / tot - 1;
        low = low + (rng * clo[s]) / tot;

        loop {
            if high < HALF {
                low <<= 1;
                high = (high << 1) | 1;
                value = (value << 1) | next_bit();
            } else if low >= HALF {
                low = (low - HALF) << 1;
                high = ((high - HALF) << 1) | 1;
                value = ((value - HALF) << 1) | next_bit();
            } else if low >= QTR && high < THREE_QTR {
                low = (low - QTR) << 1;
                high = ((high - QTR) << 1) | 1;
                value = ((value - QTR) << 1) | next_bit();
            } else {
                break;
            }
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
