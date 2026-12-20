use std::io::{self, Read, Write};

fn encode(ps: &[u32], stride: usize, r: usize, c: usize, sz: usize, out: &mut Vec<u8>, leaves: &mut usize) {
    let sum = ps[(r + sz) * stride + (c + sz)]
        + ps[r * stride + c]
        - ps[r * stride + (c + sz)]
        - ps[(r + sz) * stride + c];
    if sum == 0 {
        out.push(b'0');
        *leaves += 1;
    } else if sum == (sz * sz) as u32 {
        out.push(b'1');
        *leaves += 1;
    } else {
        out.push(b'X');
        let h = sz >> 1;
        encode(ps, stride, r, c, h, out, leaves);
        encode(ps, stride, r, c + h, h, out, leaves);
        encode(ps, stride, r + h, c, h, out, leaves);
        encode(ps, stride, r + h, c + h, h, out, leaves);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let text = std::str::from_utf8(&input).unwrap();
    let mut it = text.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();

    let stride = n + 1;
    let mut ps = vec![0u32; stride * stride];
    for r in 0..n {
        let row = it.next().unwrap().as_bytes();
        let mut row_sum = 0u32;
        let prev_off = r * stride;
        let cur_off = (r + 1) * stride;
        for c in 0..n {
            row_sum += (row[c] - b'0') as u32;
            ps[cur_off + c + 1] = ps[prev_off + c + 1] + row_sum;
        }
    }

    let mut out = Vec::with_capacity(n * n * 2 + 32);
    let mut leaves = 0usize;
    encode(&ps, stride, 0, 0, n, &mut out, &mut leaves);
    let total = out.len();
    out.push(b'\n');
    out.extend_from_slice(format!("{} {}\n", total, leaves).as_bytes());

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
