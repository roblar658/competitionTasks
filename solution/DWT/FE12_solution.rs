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

#[inline]
fn push_u64(out: &mut Vec<u8>, mut u: u64) {
    if u == 0 {
        out.push(b'0');
        return;
    }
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
    let a_len = n >> levels;

    let mut energies = Vec::with_capacity(levels + 1);
    let mut sum_a: i128 = 0;
    for _ in 0..a_len {
        let v = sc.next_i64() as i128;
        sum_a += v * v;
    }
    energies.push(sum_a);

    let mut size = a_len;
    for _ in 0..levels {
        let mut e: i128 = 0;
        for _ in 0..size {
            let v = sc.next_i64() as i128;
            e += v * v;
        }
        energies.push(e);
        size <<= 1;
    }

    let mut best = 0usize;
    for i in 1..energies.len() {
        if energies[i] > energies[best] {
            best = i;
        }
    }

    let mut out = Vec::with_capacity((levels + 1) * 20 + 16);
    for (i, &e) in energies.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i128(&mut out, e);
    }
    out.push(b'\n');
    if best == 0 {
        out.push(b'A');
        push_u64(&mut out, levels as u64);
    } else {
        out.push(b'D');
        push_u64(&mut out, (levels - best + 1) as u64);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
