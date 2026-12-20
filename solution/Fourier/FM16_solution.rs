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
    let p_min = sc.next_i64() as usize;
    let p_max = sc.next_i64() as usize;

    // Half-size RFFT (M = N complex FFT for 2N-pt zero-padded signal) + |Z|^2 + IRFFT
    let sz = n << 1;
    let m = n;
    let half = n >> 1;
    let mut z = vec![C64::new(0.0, 0.0); m];
    for item in z.iter_mut().take(half) {
        let re = sc.next_i64() as f64;
        let im = sc.next_i64() as f64;
        *item = C64::new(re, im);
    }

    fft(&mut z, false);

    let ang_sz = -2.0 * PI / (sz as f64);
    let mut w_sz = Vec::with_capacity(m);
    for k in 0..m {
        let (s, c) = (ang_sz * (k as f64)).sin_cos();
        w_sz.push(C64::new(c, s));
    }

    // P[k] = |2*X[k]|^2 for k = 0..=m
    let mut p_spec = vec![0.0_f64; m + 1];
    let x0 = 2.0 * (z[0].re + z[0].im);
    let xm = 2.0 * (z[0].re - z[0].im);
    p_spec[0] = x0 * x0;
    p_spec[m] = xm * xm;
    for k in 1..m {
        let zf = z[k];
        let zr = z[m - k].conj();
        let sr = zf.re + zr.re;
        let si = zf.im + zr.im;
        let dr = zf.re - zr.re;
        let di = zf.im - zr.im;
        let tw_re = w_sz[k].im;
        let tw_im = -w_sz[k].re;
        let xr = sr + dr * tw_re - di * tw_im;
        let xi = si + dr * tw_im + di * tw_re;
        p_spec[k] = xr * xr + xi * xi;
    }

    // Pack 2*Z_back[k] = (P[k] + P[m-k]) + i*conj(W_{2N}^k)*(P[k] - P[m-k])
    for k in 0..m {
        let s = p_spec[k] + p_spec[m - k];
        let d = p_spec[k] - p_spec[m - k];
        // i * conj(W) = (w.im, w.re)
        z[k] = C64::new(s + d * w_sz[k].im, d * w_sz[k].re);
    }

    fft(&mut z, true);

    let mut best_p = p_min;
    let mut best_raw = f64::NEG_INFINITY;
    for p in p_min..=p_max {
        let c = z[p >> 1];
        let val = if p & 1 == 1 { c.im } else { c.re };
        if val > best_raw {
            best_raw = val;
            best_p = p;
        }
    }
    let best_v = (best_raw / (8.0 * (n as f64))).round() as i64;
    println!("{} {}", best_p, best_v);
}

