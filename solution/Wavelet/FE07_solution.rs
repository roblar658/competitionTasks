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

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let levels = sc.next_usize();

    let mut bands: Vec<Vec<i64>> = Vec::with_capacity(levels + 1);
    bands.push(Vec::with_capacity(n >> levels));
    for j in (1..=levels).rev() {
        bands.push(Vec::with_capacity(n >> j));
    }
    let mut pending: Vec<Option<i64>> = vec![None; levels];

    for _ in 0..n {
        let mut v = sc.next_i64();
        let mut carried_all = true;
        for lvl in 0..levels {
            if let Some(prev) = pending[lvl].take() {
                bands[levels - lvl].push(prev - v);
                v = (prev + v) >> 1;
            } else {
                pending[lvl] = Some(v);
                carried_all = false;
                break;
            }
        }
        if carried_all {
            bands[0].push(v);
        }
    }

    let mut out = Vec::with_capacity(n * 6 + 4);
    let mut first = true;
    for band in &bands {
        for &val in band {
            if !first {
                out.push(b' ');
            }
            first = false;
            push_i64(&mut out, val);
        }
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
