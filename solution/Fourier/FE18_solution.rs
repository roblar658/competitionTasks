use std::f64::consts::PI;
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

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let k = sc.next_usize();

    if k == 0 {
        let mut s: i64 = 0;
        for _ in 0..n {
            s += sc.next_i64();
        }
        let out = format!("{}\n", s * s);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }

    let g = gcd(n, k);
    let m = n / g;
    let km = k / g;

    if m == 2 {
        let mut s: i64 = 0;
        for i in 0..n {
            let v = sc.next_i64();
            if i & 1 == 0 {
                s += v;
            } else {
                s -= v;
            }
        }
        let out = format!("{}\n", s * s);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }

    if m == 4 {
        let mut re: i64 = 0;
        let mut im: i64 = 0;
        for i in 0..n {
            let v = sc.next_i64();
            match i & 3 {
                0 => re += v,
                1 => im += v,
                2 => re -= v,
                _ => im -= v,
            }
        }
        let out = format!("{}\n", re * re + im * im);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }

    let c = 2.0 * (2.0 * PI * (km as f64) / (m as f64)).cos();
    let mut s1 = 0.0f64;
    let mut s2 = 0.0f64;
    if g > 1 {
        let mut folded = vec![0i64; m];
        let mut idx = 0usize;
        for _ in 0..n {
            folded[idx] += sc.next_i64();
            idx += 1;
            if idx == m {
                idx = 0;
            }
        }
        for v in folded {
            let s = (v as f64) + c * s1 - s2;
            s2 = s1;
            s1 = s;
        }
    } else {
        for _ in 0..n {
            let s = (sc.next_i64() as f64) + c * s1 - s2;
            s2 = s1;
            s1 = s;
        }
    }
    let p = (s1 * s1 + s2 * s2 - c * s1 * s2).max(0.0);
    let out = format!("{}\n", p.round() as i64);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
