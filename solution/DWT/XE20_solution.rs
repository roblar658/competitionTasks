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
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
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
    let Some(q) = sc.next_u64() else { return };
    let q = q as usize;

    let mut out = Vec::with_capacity(q * 32);
    for _ in 0..q {
        let r = sc.next_u64().unwrap();
        let c = sc.next_u64().unwrap();
        let l = sc.next_u64().unwrap() as u32;
        let rl = ((r - 1) >> l) + 1;
        let cl = ((c - 1) >> l) + 1;
        let detail = (r as u128) * (c as u128) - (rl as u128) * (cl as u128);
        push_u64(&mut out, rl);
        out.push(b' ');
        push_u64(&mut out, cl);
        out.push(b' ');
        push_u128(&mut out, detail);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
