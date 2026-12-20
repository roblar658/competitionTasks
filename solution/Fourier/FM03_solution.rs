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

    #[inline]
    fn conj(self) -> Self {
        Self { re: self.re, im: -self.im }
    }
}

fn fft(a: &mut [C64]) {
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
    let mut tw = vec![C64::new(1.0, 0.0); n >> 1];
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = -2.0 * PI / (len as f64);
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
    let m = n >> 1;

    // Half-size RFFT (M = N / 2) + frequency-domain Hann convolution
    let mut z = Vec::with_capacity(m);
    for _ in 0..m {
        let re = sc.next_i64() as f64;
        let im = sc.next_i64() as f64;
        z.push(C64::new(re, im));
    }
    fft(&mut z);

    // Unpack 2*X[0..=m] plus 2*conj(X[m-1]) at index m+1
    let mut x2 = vec![C64::new(0.0, 0.0); m + 2];
    x2[0] = C64::new(2.0 * (z[0].re + z[0].im), 0.0);
    x2[m] = C64::new(2.0 * (z[0].re - z[0].im), 0.0);
    let ang_n = -2.0 * PI / (n as f64);
    for k in 1..m {
        let zf = z[k];
        let zr = z[m - k].conj();
        let sum_re = zf.re + zr.re;
        let sum_im = zf.im + zr.im;
        let dif_re = zf.re - zr.re;
        let dif_im = zf.im - zr.im;
        // -i * exp(-i * 2*pi*k / N) = sin(ang) - i*cos(ang)
        let (s, c) = (ang_n * (k as f64)).sin_cos();
        let tw_re = s;
        let tw_im = -c;
        x2[k] = C64::new(
            sum_re + dif_re * tw_re - dif_im * tw_im,
            sum_im + dif_re * tw_im + dif_im * tw_re,
        );
    }
    x2[m + 1] = x2[m - 1].conj();

    // 4*Y[k] = 2*(2*X[k]) - (2*X[k-1] + 2*X[k+1]) for k = 1..=m
    let mut mags = Vec::with_capacity(m);
    let mut peak = -1.0_f64;
    let mut k_star = 1usize;
    for k in 1..=m {
        let yr = 2.0 * x2[k].re - (x2[k - 1].re + x2[k + 1].re);
        let yi = 2.0 * x2[k].im - (x2[k - 1].im + x2[k + 1].im);
        let mag = (yr * yr + yi * yi).sqrt();
        mags.push(mag);
        if mag > peak {
            peak = mag;
            k_star = k;
        }
    }

    let mut s_max = 0.0_f64;
    for (idx, &mag) in mags.iter().enumerate() {
        let k = idx + 1;
        if k.abs_diff(k_star) > 2 && mag > s_max {
            s_max = mag;
        }
    }

    let r = (100.0 * peak / s_max).round() as i64;
    println!("{} {}", k_star, r);
}

