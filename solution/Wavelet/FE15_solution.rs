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
fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut u: u64 = if v < 0 {
        out.push(b'-');
        v.wrapping_neg() as u64
    } else {
        v as u64
    };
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
    let r = sc.next_usize();
    let c = sc.next_usize();
    let hr = r >> 1;
    let hc = c >> 1;

    let mut t0 = vec![0i64; c];
    let mut t1 = vec![0i64; c];
    let mut top = Vec::with_capacity(hr * c * 5 + hr);
    let mut bot = Vec::with_capacity(hr * c * 5 + hr);

    for _ in 0..hr {
        for j in 0..hc {
            let a = sc.next_i64();
            let b = sc.next_i64();
            t0[j] = (a + b) >> 1;
            t0[hc + j] = a - b;
        }
        for j in 0..hc {
            let a = sc.next_i64();
            let b = sc.next_i64();
            t1[j] = (a + b) >> 1;
            t1[hc + j] = a - b;
        }
        for j in 0..c {
            if j > 0 {
                top.push(b' ');
                bot.push(b' ');
            }
            push_i64(&mut top, (t0[j] + t1[j]) >> 1);
            push_i64(&mut bot, t0[j] - t1[j]);
        }
        top.push(b'\n');
        bot.push(b'\n');
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(&top).unwrap();
    lock.write_all(&bot).unwrap();
}
