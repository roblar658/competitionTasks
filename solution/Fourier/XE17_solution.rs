use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline(always)]
    fn next_u64(&mut self) -> Option<u64> {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut v = 0u64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        Some(v)
    }
}

#[inline(always)]
fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[inline(always)]
fn push_u128(out: &mut Vec<u8>, mut x: u128) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 40];
    let mut i = 40;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(n) = sc.next_u64() else { return };

    let mut num = 0u128;
    let mut den = 0u128;
    for k in 0..n {
        let p = sc.next_u64().unwrap() as u128;
        num += (k as u128) * p;
        den += p;
    }

    let g = gcd_u128(num, den);
    let mut out = Vec::with_capacity(64);
    push_u128(&mut out, num / g);
    out.push(b'/');
    push_u128(&mut out, den / g);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
