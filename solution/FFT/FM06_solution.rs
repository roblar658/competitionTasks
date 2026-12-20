use std::f64::consts::PI;
use std::io::{self, Read};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let neg = if self.pos < len && b[self.pos] == b'-' {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut val = 0i64;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

#[derive(Clone, Copy)]
struct C64 {
    re: f64,
    im: f64,
}

impl C64 {
    #[inline]
    fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
}

fn fft(a: &mut [C64], invert: bool) {
    let n = a.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let sign = if invert { 1.0 } else { -1.0 };
    let mut tw = vec![C64::new(1.0, 0.0); n >> 1];
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign * 2.0 * PI / (len as f64);
        for (k, slot) in tw.iter_mut().take(half).enumerate() {
            let (s, c) = (ang * (k as f64)).sin_cos();
            *slot = C64::new(c, s);
        }
        let mut i = 0;
        while i < n {
            for k in 0..half {
                let u = a[i + k];
                let v = a[i + k + half];
                let w = tw[k];
                let vr = v.re * w.re - v.im * w.im;
                let vi = v.re * w.im + v.im * w.re;
                a[i + k] = C64::new(u.re + vr, u.im + vi);
                a[i + k + half] = C64::new(u.re - vr, u.im - vi);
            }
            i += len;
        }
        len <<= 1;
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    if buf.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&buf);
    let n = sc.next_i64() as usize;

    // Size-N 2-FFT squaring trick: z[k] = x[(N - k) % N] + i * y[k]
    let mut z = vec![C64::new(0.0, 0.0); n];
    z[0].re = sc.next_i64() as f64;
    for i in 1..n {
        z[n - i].re = sc.next_i64() as f64;
    }
    for item in z.iter_mut() {
        item.im = sc.next_i64() as f64;
    }

    fft(&mut z, false);
    for c in z.iter_mut() {
        let re = c.re * c.re - c.im * c.im;
        let im = 2.0 * c.re * c.im;
        c.re = re;
        c.im = im;
    }
    fft(&mut z, true);

    let mut best_d = 0usize;
    let mut best_im = z[0].im;
    for (d, c) in z.iter().enumerate().skip(1) {
        if c.im > best_im {
            best_im = c.im;
            best_d = d;
        }
    }
    let best_v = (best_im / (2.0 * (n as f64))).round() as i64;
    println!("{} {}", best_d, best_v);
}

