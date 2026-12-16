use std::f64::consts::PI;
use std::io::{self, Read};

#[derive(Clone, Copy)]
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
    fn add(self, other: Self) -> Self {
        Self {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }

    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }

    #[inline(always)]
    fn mul(self, other: Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }

    #[inline(always)]
    fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

fn fft(a: &mut [Complex], invert: bool) {
    let n = a.len();

    // Bit-reversal permutation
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

    // Iterativ Cooley-Tukey FFT
    let sign = if invert { 1.0 } else { -1.0 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let base_ang = sign * 2.0 * PI / (len as f64);
        let twiddles: Vec<Complex> = (0..half)
            .map(|k| {
                let ang = base_ang * (k as f64);
                Complex::new(ang.cos(), ang.sin())
            })
            .collect();

        for chunk in a.chunks_exact_mut(len) {
            let (left, right) = chunk.split_at_mut(half);
            for k in 0..half {
                let u = left[k];
                let v = right[k].mul(twiddles[k]);
                left[k] = u.add(v);
                right[k] = u.sub(v);
            }
        }
        len <<= 1;
    }

    if invert {
        let inv_n = 1.0 / (n as f64);
        for z in a.iter_mut() {
            z.re *= inv_n;
            z.im *= inv_n;
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut iter = input.split_whitespace();

    let n: usize = match iter.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let q_min: usize = iter.next().unwrap().parse().unwrap();
    let q_max: usize = iter.next().unwrap().parse().unwrap();

    // 1. Beregn X = FFT(x)
    let mut buf: Vec<Complex> = iter
        .take(n)
        .map(|s| Complex::new(s.parse::<f64>().unwrap(), 0.0))
        .collect();
    fft(&mut buf, false);

    // 2. Beregn log-effektspektret L[k] = ln(|X[k]|^2 + 1.0)
    for z in buf.iter_mut() {
        *z = Complex::new((z.norm_sqr() + 1.0).ln(), 0.0);
    }

    // 3. Beregn det reelle effekt-cepstrum c[q] = Re(IFFT(L)[q])
    fft(&mut buf, true);

    // 4. Find tau* i [Q_min, Q_max] der maksimerer c[q]
    let mut best_q = q_min;
    let mut best_val = f64::NEG_INFINITY;
    for q in q_min..=q_max {
        if buf[q].re > best_val {
            best_val = buf[q].re;
            best_q = q;
        }
    }

    println!("{}", best_q);
}
