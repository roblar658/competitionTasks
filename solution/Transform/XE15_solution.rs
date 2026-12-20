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
    fn skip_ws(&mut self) {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn next_token(&mut self) -> Option<&'a [u8]> {
        self.skip_ws();
        if self.pos >= self.buf.len() {
            return None;
        }
        let start = self.pos;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        Some(&self.buf[start..self.pos])
    }

    #[inline(always)]
    fn next_u64(&mut self) -> u64 {
        self.skip_ws();
        let mut v = 0u64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        v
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

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(mode) = sc.next_token() else { return };
    let n = sc.next_u64() as usize;

    let mut out = Vec::with_capacity(n * 12 + 4);
    if mode == b"ENC" {
        for i in 0..n {
            if i > 0 {
                out.push(b' ');
            }
            let x = sc.next_u64();
            push_u64(&mut out, x ^ (x >> 1));
        }
    } else {
        for i in 0..n {
            if i > 0 {
                out.push(b' ');
            }
            let mut g = sc.next_u64();
            g ^= g >> 1;
            g ^= g >> 2;
            g ^= g >> 4;
            g ^= g >> 8;
            g ^= g >> 16;
            g ^= g >> 32;
            push_u64(&mut out, g);
        }
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
