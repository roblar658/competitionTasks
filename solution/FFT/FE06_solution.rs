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
    let q = sc.next_usize();
    let mut lut = [1u64; 2049];
    for (s, slot) in lut.iter_mut().enumerate().skip(3) {
        *slot = (s as u64 - 1).next_power_of_two();
    }
    let mut out = Vec::with_capacity(q * 16 + 4);
    for _ in 0..q {
        let a = sc.next_i64() as u64;
        let b = sc.next_i64() as u64;
        let s = a + b;
        let n = if s <= 2048 {
            lut[s as usize]
        } else {
            (s - 1).next_power_of_two()
        };
        push_u64(&mut out, n);
        out.push(b' ');
        push_u64(&mut out, (n << 1) - s);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
