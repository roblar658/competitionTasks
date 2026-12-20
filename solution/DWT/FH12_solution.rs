use std::fmt::Write;
use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

#[inline]
fn legall53_1d_inv(a: &mut [i64], s: &mut [i64], d: &mut [i64]) {
    let m = a.len();
    let ms = (m + 1) >> 1;
    let md = m >> 1;
    s[..ms].copy_from_slice(&a[..ms]);
    d[..md].copy_from_slice(&a[ms..]);

    if ms == md {
        s[0] -= (d[0] + 1) >> 1;
        for i in 1..ms {
            s[i] -= (d[i - 1] + d[i] + 2) >> 2;
        }
        for i in 0..md - 1 {
            d[i] += (s[i] + s[i + 1]) >> 1;
        }
        d[md - 1] += s[ms - 1];
    } else {
        s[0] -= (d[0] + 1) >> 1;
        for i in 1..md {
            s[i] -= (d[i - 1] + d[i] + 2) >> 2;
        }
        s[md] -= (d[md - 1] + 1) >> 1;
        for i in 0..md {
            d[i] += (s[i] + s[i + 1]) >> 1;
        }
    }
    for i in 0..ms {
        a[i << 1] = s[i];
    }
    for i in 0..md {
        a[(i << 1) | 1] = d[i];
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let rows = sc.next_i64() as usize;
    let cols = sc.next_i64() as usize;
    let levels = sc.next_i64() as usize;
    let mut mat = Vec::with_capacity(rows * cols);
    for _ in 0..(rows * cols) {
        mat.push(sc.next_i64());
    }

    let mut dims = Vec::with_capacity(levels);
    let mut r = rows;
    let mut c = cols;
    for _ in 0..levels {
        dims.push((r, c));
        r = (r + 1) >> 1;
        c = (c + 1) >> 1;
    }

    let max_dim = rows.max(cols);
    let mut s_buf = vec![0i64; (max_dim + 1) >> 1];
    let mut d_buf = vec![0i64; max_dim >> 1];
    let mut col_buf = vec![0i64; rows];

    for &(r, c) in dims.iter().rev() {
        if r >= 2 {
            for j in 0..c {
                for i in 0..r {
                    col_buf[i] = mat[i * cols + j];
                }
                legall53_1d_inv(&mut col_buf[..r], &mut s_buf, &mut d_buf);
                for i in 0..r {
                    mat[i * cols + j] = col_buf[i];
                }
            }
        }
        if c >= 2 {
            for i in 0..r {
                let off = i * cols;
                legall53_1d_inv(&mut mat[off..off + c], &mut s_buf, &mut d_buf);
            }
        }
    }

    let mut out = String::with_capacity(rows * cols * 6);
    for i in 0..rows {
        let off = i * cols;
        for j in 0..cols {
            if j > 0 {
                out.push(' ');
            }
            write!(out, "{}", mat[off + j]).unwrap();
        }
        out.push('\n');
    }
    print!("{}", out);
}
