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

#[inline]
fn push_i128(out: &mut Vec<u8>, v: i128) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut u: u128 = if v < 0 {
        out.push(b'-');
        v.wrapping_neg() as u128
    } else {
        v as u128
    };
    let mut buf = [0u8; 40];
    let mut k = 40;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let d = sc.next_usize();
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64());
    }
    let mut y = vec![0i64; n];
    if d == 0 {
        y.copy_from_slice(&x);
    } else {
        y[..d].copy_from_slice(&x[n - d..]);
        y[d..].copy_from_slice(&x[..n - d]);
    }
    let mut rd: i128 = 0;
    for i in 0..n {
        rd += (x[i] as i128) * (y[i] as i128);
    }
    let mut out = Vec::with_capacity(n * 8 + 48);
    push_i128(&mut out, rd);
    out.push(b'\n');
    for (i, &v) in y.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
