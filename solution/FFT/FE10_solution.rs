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
    let n = sc.next_usize();
    let s = sc.next_usize();
    let m = sc.next_usize();
    let h = 1usize << (s - 1);
    let g = n >> s;
    let mask = h - 1;
    let hi = !mask;

    let mut out = Vec::with_capacity(m * 14 + 32);
    push_u64(&mut out, g as u64);
    out.push(b' ');
    push_u64(&mut out, h as u64);
    out.push(b'\n');
    for t in 0..m {
        let i = ((t & hi) << 1) | (t & mask);
        push_u64(&mut out, i as u64);
        out.push(b' ');
        push_u64(&mut out, (i + h) as u64);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
