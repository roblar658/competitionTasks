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
    fn next_u128(&mut self) -> Option<u128> {
        self.skip_ws();
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut v = 0u128;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as u128;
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
    let Some(p) = sc.next_u128() else { return };
    let p = p as u32;
    let k = sc.next_u128().unwrap() as usize;
    let mut x = sc.next_u128().unwrap();
    let n = sc.next_u128().unwrap() as usize;
    let m = 1usize << p;
    let mask = (m - 1) as u128;

    let mut lut = vec![(0u8, 0u128, 0u128); m];
    let mut cum = 0usize;
    for _ in 0..k {
        let ch = sc.next_token()[0];
        let f = sc.next_u128().unwrap() as usize;
        let entry = (ch, f as u128, cum as u128);
        lut[cum..cum + f].fill(entry);
        cum += f;
    }

    let mut msg = vec![0u8; n];
    for pos in (0..n).rev() {
        let slot = x & mask;
        let (ch, f, c) = lut[slot as usize];
        msg[pos] = ch;
        x = f * (x >> p) + (slot - c);
    }

    let mut out = Vec::with_capacity(n + 32);
    out.extend_from_slice(&msg);
    out.push(b'\n');
    push_u128(&mut out, x);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
