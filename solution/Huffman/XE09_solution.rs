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
    fn next_usize(&mut self) -> Option<usize> {
        self.skip_ws();
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut v = 0usize;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        Some(v)
    }

    #[inline(always)]
    fn next_token(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        &self.buf[start..self.pos]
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

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(k) = sc.next_usize() else { return };

    let mut tbl: [&[u8]; 26] = [&[]; 26];
    for _ in 0..k {
        let ch = (sc.next_token()[0] - b'A') as usize;
        let code = sc.next_token();
        tbl[ch] = code;
    }

    let msg = sc.next_token();
    let mut bits = Vec::with_capacity(msg.len() * 8);
    for &b in msg {
        bits.extend_from_slice(tbl[(b - b'A') as usize]);
    }

    let total = bits.len() as i64;
    let saved = ((msg.len() as i64) << 3) - total;

    let mut out = Vec::with_capacity(bits.len() + 32);
    push_i64(&mut out, total);
    out.push(b' ');
    push_i64(&mut out, saved);
    out.push(b'\n');
    out.extend_from_slice(&bits);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
