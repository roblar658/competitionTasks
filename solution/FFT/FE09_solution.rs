use std::io::{self, Read, Write};

struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }
    #[inline]
    fn skip_ws(&mut self) {
        let b = self.b;
        let len = b.len();
        while self.i < len && b[self.i] <= b' ' {
            self.i += 1;
        }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let b = self.b;
        let len = b.len();
        let mut neg = false;
        if self.i < len && b[self.i] == b'-' {
            neg = true;
            self.i += 1;
        }
        let mut v: i64 = 0;
        while self.i < len && b[self.i] > b' ' {
            v = v * 10 + (b[self.i] - b'0') as i64;
            self.i += 1;
        }
        if neg { -v } else { v }
    }
    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_i64() as usize
    }
}

#[inline]
fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut u: u64 = if v < 0 {
        out.push(b'-');
        v.wrapping_neg() as u64
    } else {
        v as u64
    };
    let mut buf = [0u8; 20];
    let mut k = 20;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

fn schoolbook(a: &[i64], b: &[i64], out: &mut [i64]) {
    for (i, &ai) in a.iter().enumerate() {
        let slice = &mut out[i..i + b.len()];
        for (o, &bj) in slice.iter_mut().zip(b.iter()) {
            *o += ai * bj;
        }
    }
}

fn karatsuba(a: &[i64], b: &[i64]) -> Vec<i64> {
    let n = a.len();
    let mut out = vec![0i64; 2 * n - 1];
    if n <= 32 {
        schoolbook(a, b, &mut out);
        return out;
    }
    let lo = n >> 1;
    let (a0, a1) = a.split_at(lo);
    let (b0, b1) = b.split_at(lo);

    let z0 = karatsuba(a0, b0);
    let z2 = karatsuba(a1, b1);

    let mut sa = a1.to_vec();
    let mut sb = b1.to_vec();
    for i in 0..lo {
        sa[i] += a0[i];
        sb[i] += b0[i];
    }
    let z1 = karatsuba(&sa, &sb);

    for (i, &v) in z0.iter().enumerate() {
        out[i] += v;
    }
    let off2 = lo << 1;
    for (i, &v) in z2.iter().enumerate() {
        out[off2 + i] += v;
    }
    for i in 0..z1.len() {
        let mut mid = z1[i] - z2[i];
        if i < z0.len() {
            mid -= z0[i];
        }
        out[lo + i] += mid;
    }
    out
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let m = sc.next_usize();
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64());
    }
    let mut h = Vec::with_capacity(m);
    for _ in 0..m {
        h.push(sc.next_i64());
    }
    let out_len = n + m - 1;
    let y = if n <= 32 || m <= 32 {
        let mut res = vec![0i64; out_len];
        schoolbook(&x, &h, &mut res);
        res
    } else {
        let sz = n.max(m);
        x.resize(sz, 0);
        h.resize(sz, 0);
        karatsuba(&x, &h)
    };

    let mut out = Vec::with_capacity(out_len * 10 + 4);
    for (i, &v) in y[..out_len].iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
