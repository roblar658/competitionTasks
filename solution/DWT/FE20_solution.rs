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
    let m = sc.next_usize();
    let mut sp = Vec::with_capacity(m);
    for _ in 0..m {
        sp.push(sc.next_i64());
    }
    let mut dp = Vec::with_capacity(m);
    for _ in 0..m {
        dp.push(sc.next_i64());
    }

    let mut out = Vec::with_capacity(m * 12 + 4);
    let mut s_prev = sp[0] - ((dp[0] + dp[0] + 2) >> 2);
    let mut dp_prev = dp[0];
    for i in 1..m {
        let dp_cur = dp[i];
        let s_cur = sp[i] - ((dp_prev + dp_cur + 2) >> 2);
        let d_prev = dp_prev + ((s_prev + s_cur) >> 1);
        push_i64(&mut out, s_prev);
        out.push(b' ');
        push_i64(&mut out, d_prev);
        out.push(b' ');
        s_prev = s_cur;
        dp_prev = dp_cur;
    }
    push_i64(&mut out, s_prev);
    out.push(b' ');
    push_i64(&mut out, dp_prev + s_prev);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
