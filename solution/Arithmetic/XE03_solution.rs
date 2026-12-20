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
    let Some(k) = sc.next_u128() else { return };
    let k = k as usize;

    let mut tbl = [(0u128, 0u128); 91];
    let mut total = 0u128;
    for _ in 0..k {
        let ch = sc.next_token()[0] as usize;
        let f = sc.next_u128().unwrap();
        tbl[ch] = (total, total + f);
        total += f;
    }

    let msg = sc.next_token();
    let mut low = 0u128;
    let mut high = 1u128;
    let mut denom = 1u128;
    for &b in msg {
        let (c_lo, c_hi) = tbl[b as usize];
        let w = high - low;
        let base = low * total;
        low = base + w * c_lo;
        high = base + w * c_hi;
        denom *= total;
    }

    let mut out = Vec::with_capacity(96);
    push_u128(&mut out, low);
    out.push(b' ');
    push_u128(&mut out, high);
    out.push(b' ');
    push_u128(&mut out, denom);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
