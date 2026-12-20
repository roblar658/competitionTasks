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

#[inline]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x == 0 {
        out.push(b'0');
        return;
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
    let w = sc.next_i64() as usize;
    let h = sc.next_i64() as usize;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64() as f64);
    }

    // Half-size RFFT (M = W / 2) + frequency-domain Hann convolution with precomputed tables
    let m = w >> 1;
    let mut rev = vec![0usize; m];
    let bits = m.trailing_zeros();
    for (i, slot) in rev.iter_mut().enumerate() {
        *slot = i.reverse_bits() >> (usize::BITS - bits);
    }

    let ang_w = -2.0 * PI / (w as f64);
    let mut w_full = Vec::with_capacity(m);
    for k in 0..m {
        let (s, c) = (ang_w * (k as f64)).sin_cos();
        w_full.push(C64::new(c, s));
    }
    // Precompute -i * W_W^k for RFFT unpack
    let mut tw_unpack = Vec::with_capacity(m);
    for k in 0..m {
        tw_unpack.push(C64::new(w_full[k].im, -w_full[k].re));
    }

    let mut z = vec![C64::new(0.0, 0.0); m];
    let mut x2 = vec![C64::new(0.0, 0.0); m + 2];
    let mut out = Vec::with_capacity(((n - w) / h + 1) * 4);

    let mut start = 0usize;
    let mut first = true;
    while start + w <= n {
        let frame = &x[start..start + w];
        for j in 0..m {
            z[rev[j]] = C64::new(frame[j << 1], frame[(j << 1) | 1]);
        }

        let mut len = 2usize;
        while len <= m {
            let half = len >> 1;
            let stride = m / len;
            let mut i = 0;
            while i < m {
                for k in 0..half {
                    let u = z[i + k];
                    let v = z[i + k + half];
                    let tw = w_full[(k * stride) << 1];
                    let vr = v.re * tw.re - v.im * tw.im;
                    let vi = v.re * tw.im + v.im * tw.re;
                    z[i + k] = C64::new(u.re + vr, u.im + vi);
                    z[i + k + half] = C64::new(u.re - vr, u.im - vi);
                }
                i += len;
            }
            len <<= 1;
        }

        x2[0] = C64::new(2.0 * (z[0].re + z[0].im), 0.0);
        x2[m] = C64::new(2.0 * (z[0].re - z[0].im), 0.0);
        for k in 1..m {
            let zf = z[k];
            let zr = z[m - k].conj();
            let sr = zf.re + zr.re;
            let si = zf.im + zr.im;
            let dr = zf.re - zr.re;
            let di = zf.im - zr.im;
            let tw = tw_unpack[k];
            x2[k] = C64::new(sr + dr * tw.re - di * tw.im, si + dr * tw.im + di * tw.re);
        }
        x2[m + 1] = x2[m - 1].conj();

        let mut best_k = 1usize;
        let mut best_p = -1.0_f64;
        for k in 1..=m {
            let yr = 2.0 * x2[k].re - (x2[k - 1].re + x2[k + 1].re);
            let yi = 2.0 * x2[k].im - (x2[k - 1].im + x2[k + 1].im);
            let p = yr * yr + yi * yi;
            if p > best_p {
                best_p = p;
                best_k = k;
            }
        }

        if !first {
            out.push(b' ');
        }
        first = false;
        push_usize(&mut out, best_k);
        start += h;
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

