use std::io::{self, Read, Write};

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut idx = 0usize;
    let len = buf.len();

    let next_u64 = |idx: &mut usize| -> u64 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let mut v = 0u64;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as u64;
            *idx += 1;
        }
        v
    };

    let mut gamma: Vec<Vec<u8>> = vec![Vec::new(); 65];
    for l in 1usize..=64 {
        let k = (usize::BITS - 1 - l.leading_zeros()) as usize;
        let mut g = Vec::with_capacity(2 * k + 1);
        g.resize(k, b'0');
        for b in (0..=k).rev() {
            g.push(b'0' + (((l >> b) & 1) as u8));
        }
        gamma[l] = g;
    }

    let n = next_u64(&mut idx) as usize;
    let mut out = Vec::with_capacity(n * 32 + 1);
    for _ in 0..n {
        let x = next_u64(&mut idx);
        let l = (64 - x.leading_zeros()) as usize;
        out.extend_from_slice(&gamma[l]);
        for b in (0..(l - 1)).rev() {
            out.push(b'0' + (((x >> b) & 1) as u8));
        }
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
