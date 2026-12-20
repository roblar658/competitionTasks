use std::f64::consts::PI;
use std::io::{self, Read, Write};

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

#[inline]
fn push_i64(out: &mut Vec<u8>, mut x: i64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    if x < 0 {
        out.push(b'-');
        x = -x;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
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
    let k_lo = sc.next_i64() as usize;
    let k_hi = sc.next_i64() as usize;
    let m = n >> 1;

    // Half-size RFFT (M = N / 2) + bandpass mask + Half-size IRFFT
    let mut z = Vec::with_capacity(m);
    for _ in 0..m {
        let re = sc.next_i64() as f64;
        let im = sc.next_i64() as f64;
        z.push(C64::new(re, im));
    }
    fft(&mut z, false);

    let ang_n = -2.0 * PI / (n as f64);
    let mut w_n = Vec::with_capacity(m);
    for k in 0..m {
        let (s, c) = (ang_n * (k as f64)).sin_cos();
        w_n.push(C64::new(c, s));
    }

    let mut x2 = vec![C64::new(0.0, 0.0); m + 1];
    if k_hi == m {
        x2[m] = C64::new(2.0 * (z[0].re - z[0].im), 0.0);
    }
    let lo_mid = k_lo.max(1);
    let hi_mid = k_hi.min(m - 1);
    for k in lo_mid..=hi_mid {
        let zf = z[k];
        let zr = z[m - k].conj();
        let sr = zf.re + zr.re;
        let si = zf.im + zr.im;
        let dr = zf.re - zr.re;
        let di = zf.im - zr.im;
        // -i * W_N^k = (im, -re)
        let tw_re = w_n[k].im;
        let tw_im = -w_n[k].re;
        x2[k] = C64::new(sr + dr * tw_re - di * tw_im, si + dr * tw_im + di * tw_re);
    }

    // Pack 4*Z_back[0..m-1]
    for k in 0..m {
        let xf = x2[k];
        let xr = x2[m - k].conj();
        let sr = xf.re + xr.re;
        let si = xf.im + xr.im;
        let dr = xf.re - xr.re;
        let di = xf.im - xr.im;
        // i * conj(W_N^k) = (im, re)
        let tw_re = w_n[k].im;
        let tw_im = w_n[k].re;
        z[k] = C64::new(sr + dr * tw_re - di * tw_im, si + dr * tw_im + di * tw_re);
    }

    fft(&mut z, true);

    let scale = 0.5 / (n as f64);
    let mut out = Vec::with_capacity(n * 8);
    for (j, c) in z.iter().enumerate() {
        if j > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, (c.re * scale).round() as i64);
        out.push(b' ');
        push_i64(&mut out, (c.im * scale).round() as i64);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

