use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let k: usize = it.next().unwrap().parse().unwrap();

    let mut items: Vec<(usize, u8)> = Vec::with_capacity(k);
    for _ in 0..k {
        let sym = it.next().unwrap().as_bytes()[0];
        let len: usize = it.next().unwrap().parse().unwrap();
        items.push((len, sym));
    }
    let msg = it.next().unwrap().as_bytes();
    items.sort_unstable();

    let mut table_bits = [[0u8; 16]; 256];
    let mut table_len = [0usize; 256];

    let mut out = Vec::with_capacity(k * 20 + msg.len() * 6 + 16);
    let mut code: u32 = 0;
    let mut prev_len: usize = 0;

    for (idx, &(len, sym)) in items.iter().enumerate() {
        if idx == 0 {
            code = 0;
        } else {
            code = (code + 1) << (len - prev_len);
        }
        prev_len = len;

        out.push(sym);
        out.push(b' ');
        let entry = &mut table_bits[sym as usize];
        for i in 0..len {
            let bit = b'0' + (((code >> (len - 1 - i)) & 1) as u8);
            entry[i] = bit;
            out.push(bit);
        }
        table_len[sym as usize] = len;
        out.push(b'\n');
    }

    for &b in msg {
        let l = table_len[b as usize];
        out.extend_from_slice(&table_bits[b as usize][..l]);
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
