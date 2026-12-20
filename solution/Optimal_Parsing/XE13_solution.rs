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
        let mut v = 0i64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(v)
    }
}

#[inline(always)]
fn push_i64(out: &mut Vec<u8>, mut x: i64) {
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
    let Some(n) = sc.next_i64() else { return };
    let b = sc.next_i64().unwrap();
    let p = sc.next_i64().unwrap();

    let ans = if p == 0 {
        let mut total = 0i64;
        for _ in 0..n {
            let v = sc.next_i64().unwrap();
            let u = v + 1;
            total += if b < u { b } else { u };
        }
        total
    } else {
        let delta = 1 - b;
        let neg_p = -p;
        let mut f = 0i64;
        let mut d = sc.next_i64().unwrap() + delta;
        for _ in 1..n {
            let w = sc.next_i64().unwrap() + delta;
            if d < neg_p {
                f += d + p;
                d = neg_p + w;
            } else if d > p {
                d = p + w;
            } else {
                d += w;
            }
        }
        n * b + f + if d < 0 { d } else { 0 }
    };

    let mut out = Vec::with_capacity(24);
    push_i64(&mut out, ans);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
