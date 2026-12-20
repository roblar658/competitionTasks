use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let l: usize = it.next().unwrap().parse().unwrap();
    let k: usize = it.next().unwrap().parse().unwrap();

    let mut syms = Vec::with_capacity(k);
    let mut freqs = Vec::with_capacity(k);
    for _ in 0..k {
        let ch = it.next().unwrap().as_bytes()[0];
        let f: usize = it.next().unwrap().parse().unwrap();
        syms.push(ch);
        freqs.push(f);
    }
    let msg = it.next().unwrap().as_bytes();

    // Zstd / FSE O(L) table spread
    let step = (l >> 1) + (l >> 3) + 3;
    let mask = l - 1;
    let mut table = vec![0usize; l];
    let mut pos = 0usize;
    for s in 0..k {
        for _ in 0..freqs[s] {
            table[pos] = s;
            pos = (pos + step) & mask;
        }
    }

    let mut sym_slots: Vec<Vec<usize>> = freqs.iter().map(|&f| Vec::with_capacity(f)).collect();
    for (slot, &s) in table.iter().enumerate() {
        sym_slots[s].push(slot);
    }

    // Collet O(L) FSE direct tables indexed by ASCII byte
    let log_l = l.trailing_zeros();
    let mut split_a = [0usize; 128];
    let mut nb_hi_a = [0u32; 128];
    let mut nb_lo_a = [0u32; 128];
    let mut f_a = [0usize; 128];
    let mut sym_of_ch = [0usize; 128];
    for s in 0..k {
        let o = syms[s] as usize;
        let f = freqs[s];
        let p_bit = usize::BITS - 1 - f.leading_zeros();
        let nb_hi = log_l - p_bit;
        split_a[o] = f << nb_hi;
        nb_hi_a[o] = nb_hi;
        nb_lo_a[o] = nb_hi.saturating_sub(1);
        f_a[o] = f;
        sym_of_ch[o] = s;
    }

    let mut state = 0usize;
    let mut bits = Vec::with_capacity(msg.len() * (log_l as usize) + 16);
    for &ch in msg {
        let o = ch as usize;
        let full = l + state;
        let nb = if full >= split_a[o] {
            nb_hi_a[o]
        } else {
            nb_lo_a[o]
        };
        for b in (0..nb).rev() {
            bits.push(b'0' + (((full >> b) & 1) as u8));
        }
        let s = sym_of_ch[o];
        state = sym_slots[s][(full >> nb) - f_a[o]];
    }

    let preview_len = l.min(64);
    let mut out = Vec::with_capacity(bits.len() + preview_len + 64);
    let hdr = format!("{} {}\n", state, bits.len());
    out.extend_from_slice(hdr.as_bytes());
    for &s in &table[..preview_len] {
        out.push(syms[s]);
    }
    out.push(b'\n');
    if bits.is_empty() {
        out.push(b'-');
    } else {
        out.extend_from_slice(&bits);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
