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
    fn next_i64(&mut self) -> Option<i64> {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut neg = false;
        if self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut v = 0i64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(if neg { -v } else { v })
    }
}

#[inline(always)]
fn push_i64(out: &mut Vec<u8>, mut x: i64) {
    if x < 0 {
        out.push(b'-');
        x = -x;
    }
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 20;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

#[inline(always)]
fn push_i128(out: &mut Vec<u8>, mut x: i128) {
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
    let Some(n) = sc.next_i64() else { return };
    let n = n as usize;

    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64().unwrap());
        b.push(sc.next_i64().unwrap());
    }

    let mut re = Vec::with_capacity(n);
    let mut im = Vec::with_capacity(n);
    let mut energy = 0i128;
    for i in 0..n {
        let c = sc.next_i64().unwrap();
        let d = sc.next_i64().unwrap();
        let r = a[i] * c - b[i] * d;
        let m = a[i] * d + b[i] * c;
        re.push(r);
        im.push(m);
        energy += (r as i128) * (r as i128) + (m as i128) * (m as i128);
    }

    let mut out = Vec::with_capacity(n * 20 + 32);
    push_i128(&mut out, energy);
    out.push(b'\n');
    for i in 0..n {
        push_i64(&mut out, re[i]);
        out.push(b' ');
        push_i64(&mut out, im[i]);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
