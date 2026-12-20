use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let d: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let s = it.next().unwrap().as_bytes();

    let num_ctx = 1usize << d;
    let mask = num_ctx - 1;
    let mut c0_arr = vec![1u64; num_ctx];
    let mut tot_arr = vec![2u64; num_ctx];
    let mut ctx = 0usize;

    let mut low: u64 = 0;
    let mut high: u64 = 0xFFFF_FFFF;
    let mut pending: usize = 0;
    const HALF: u64 = 1u64 << 31;
    const QTR: u64 = 1u64 << 30;
    const THREE_QTR: u64 = 3u64 << 30;

    let mut bits: Vec<u8> = Vec::with_capacity(s.len() + 64);

    for &ch in s {
        let mut c0 = c0_arr[ctx];
        let mut tot = tot_arr[ctx];
        let split = low + ((high - low + 1) * c0) / tot - 1;
        let bit = (ch - b'0') as usize;
        if bit == 0 {
            high = split;
            c0 += 1;
        } else {
            low = split + 1;
        }

        loop {
            if high < HALF {
                bits.push(b'0');
                if pending > 0 {
                    bits.resize(bits.len() + pending, b'1');
                    pending = 0;
                }
                low <<= 1;
                high = (high << 1) | 1;
            } else if low >= HALF {
                bits.push(b'1');
                if pending > 0 {
                    bits.resize(bits.len() + pending, b'0');
                    pending = 0;
                }
                low = (low - HALF) << 1;
                high = ((high - HALF) << 1) | 1;
            } else if low >= QTR && high < THREE_QTR {
                pending += 1;
                low = (low - QTR) << 1;
                high = ((high - QTR) << 1) | 1;
            } else {
                break;
            }
        }

        tot += 1;
        if tot == 1024 {
            tot = 512 + (c0 & 1);
            c0 = (c0 + 1) >> 1;
        }
        c0_arr[ctx] = c0;
        tot_arr[ctx] = tot;
        ctx = ((ctx << 1) | bit) & mask;
    }

    pending += 1;
    if low < QTR {
        bits.push(b'0');
        bits.resize(bits.len() + pending, b'1');
    } else {
        bits.push(b'1');
        bits.resize(bits.len() + pending, b'0');
    }

    let stdout = io::stdout();
    let mut handle = io::BufWriter::new(stdout.lock());
    writeln!(handle, "{}", bits.len()).unwrap();
    handle.write_all(&bits).unwrap();
    handle.write_all(b"\n").unwrap();
}
