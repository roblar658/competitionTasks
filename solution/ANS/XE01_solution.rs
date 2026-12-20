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
    fn next_u64(&mut self) -> Option<u64> {
        self.skip_ws();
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
    let Some(p) = sc.next_u64() else { return };
    let k = sc.next_u64().unwrap() as usize;
    let mut x = sc.next_u64().unwrap() as u128;
    let m = 1u128 << p;

    let mut tbl = [(0u128, 0u128, 0u128); 91];
    let mut cum = 0u128;
    for _ in 0..k {
        let ch = sc.next_token()[0] as usize;
        let f = sc.next_u64().unwrap() as u128;
        tbl[ch] = (f, m - f, cum);
        cum += f;
    }

    let msg = sc.next_token();
    for &b in msg {
        let (f, mf, c) = tbl[b as usize];
        x += (x / f) * mf + c;
    }

    let mut out = Vec::with_capacity(32);
    push_u128(&mut out, x);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
