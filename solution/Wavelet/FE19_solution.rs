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

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let half = n >> 1;
    let mut best_i = 0usize;
    let mut best_abs: i64 = -1;
    let mut best_d: i64 = 0;
    for i in 0..half {
        let a = sc.next_i64();
        let b = sc.next_i64();
        let d = a - b;
        let ad = d.abs();
        if ad > best_abs {
            best_abs = ad;
            best_d = d;
            best_i = i;
        }
    }
    let out = format!("{} {} {}\n", best_i, best_abs, best_d);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
