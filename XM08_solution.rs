use std::io::{self, Read, Write};

fn parse_usize(bytes: &[u8]) -> usize {
    let mut val = 0;
    for &b in bytes {
        val = val * 10 + (b - b'0') as usize;
    }
    val
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();

    let mut it = buf
        .split(|b| b.is_ascii_whitespace())
        .filter(|s| !s.is_empty());

    let Some(k_bytes) = it.next() else {
        return;
    };
    let k = parse_usize(k_bytes);
    let n = parse_usize(it.next().unwrap());

    let mut active = [(0u8, 0u8); 26];
    let mut active_len = 0;
    for _ in 0..k {
        let sym = it.next().unwrap()[0];
        let length = parse_usize(it.next().unwrap()) as u8;
        if length > 0 {
            active[active_len] = (length, sym);
            active_len += 1;
        }
    }

    let bitstring = it.next().unwrap();

    // Sorter på bitlengde stigende, deretter alfabetisk (ASCII)
    active[..active_len].sort_unstable();

    // Tildel kanoniske koder (RFC 1951) og bygg oppslagstabeller per bitlengde
    let mut first_code = [0u32; 16];
    let mut count = [0u32; 16];
    let mut offset = [0usize; 16];
    let mut symbols = [0u8; 26];

    let mut code = 0u32;
    let mut prev_len = 0u8;
    for (i, &(length, sym)) in active[..active_len].iter().enumerate() {
        symbols[i] = sym;
        if i == 0 {
            code = 0;
        } else {
            code = (code + 1) << (length - prev_len);
        }
        let len_idx = length as usize;
        if count[len_idx] == 0 {
            first_code[len_idx] = code;
            offset[len_idx] = i;
        }
        count[len_idx] += 1;
        prev_len = length;
    }

    // Dekod bitstrengen bit for bit i O(1) per bit
    let mut out = Vec::with_capacity(n + 1);
    let mut cur_code = 0u32;
    let mut cur_len = 0usize;
    for &b in bitstring {
        cur_code = (cur_code << 1) | u32::from(b & 1);
        cur_len += 1;
        let diff = cur_code.wrapping_sub(first_code[cur_len]);
        if diff < count[cur_len] {
            out.push(symbols[offset[cur_len] + diff as usize]);
            if out.len() == n {
                break;
            }
            cur_code = 0;
            cur_len = 0;
        }
    }

    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}
