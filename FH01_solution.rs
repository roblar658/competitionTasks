use std::f64::consts::PI;
use std::io::{self, Read};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    #[inline(always)]
    fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    #[inline(always)]
    fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    #[inline(always)]
    fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

impl Add for Complex {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl Sub for Complex {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl Mul for Complex {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn next_i64(&mut self) -> Option<i64> {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= len {
            return None;
        }
        let mut neg = false;
        if self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        } else if self.buf[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos].is_ascii_digit() {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(if neg { -val } else { val })
    }
}

fn fft(a: &mut [Complex], invert: bool) {
    let n = a.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }

    let sign = if invert { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang_step = sign * (2.0 * PI / (len as f64));
        let twiddles: Vec<Complex> = (0..half)
            .map(|k| {
                let (s, c) = (ang_step * (k as f64)).sin_cos();
                Complex::new(c, s)
            })
            .collect();

        for chunk in a.chunks_exact_mut(len) {
            let (left, right) = chunk.split_at_mut(half);
            for k in 0..half {
                let u = left[k];
                let v = right[k] * twiddles[k];
                left[k] = u + v;
                right[k] = u - v;
            }
        }
        len <<= 1;
    }

    if invert {
        let inv_n = 1.0 / (n as f64);
        for x in a.iter_mut() {
            x.re *= inv_n;
            x.im *= inv_n;
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let n = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };

    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64().unwrap() as f64);
    }

    let half_n = n >> 1;
    let m = (n + half_n).next_power_of_two();
    let two_n = 2 * n;
    let scale = PI / (n as f64);

    let chirp: Vec<Complex> = (0..n)
        .map(|k| {
            let rem = (k * k) % two_n;
            let (s, c) = ((rem as f64) * scale).sin_cos();
            Complex::new(c, s)
        })
        .collect();

    let mut a = vec![Complex::default(); m];
    for k in 0..n {
        let c = chirp[k].conj();
        a[k] = Complex::new(x[k] * c.re, x[k] * c.im);
    }

    let mut b = vec![Complex::default(); m];
    b[..=half_n].copy_from_slice(&chirp[..=half_n]);
    for k in 1..n {
        b[m - k] = chirp[k];
    }

    fft(&mut a, false);
    fft(&mut b, false);
    for (ai, bi) in a.iter_mut().zip(b.iter()) {
        *ai = *ai * *bi;
    }
    fft(&mut a, true);

    let mut best_k = 1usize;
    let mut best_norm_sq = -1.0f64;
    for k in 1..=half_n {
        let ns = a[k].norm_sq();
        if ns > best_norm_sq {
            best_norm_sq = ns;
            best_k = k;
        }
    }

    let best_mag = best_norm_sq.sqrt().round() as i64;
    println!("{} {}", best_k, best_mag);
}
