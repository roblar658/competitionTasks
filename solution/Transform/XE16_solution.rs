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
    fn next_usize(&mut self) -> usize {
        self.skip_ws();
        let mut v = 0usize;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        v
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(mode) = sc.next_token() else { return };
    let w = sc.next_usize();
    let n = sc.next_usize();
    let total = w * n;

    let mut data: Vec<&[u8]> = Vec::with_capacity(total);
    for _ in 0..total {
        data.push(sc.next_token().unwrap());
    }

    let mut out = Vec::with_capacity(total * 4 + 4);
    let mut first = true;
    if mode == b"SHUFFLE" {
        for b in 0..w {
            for i in 0..n {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.extend_from_slice(data[i * w + b]);
            }
        }
    } else {
        for i in 0..n {
            for b in 0..w {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.extend_from_slice(data[b * n + i]);
            }
        }
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
