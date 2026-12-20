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

    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_i64() as usize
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
        let (ws, wc) = ang.sin_cos();
        let mut w_re = 1.0;
        let mut w_im = 0.0;
        for slot in tw.iter_mut().take(half) {
            *slot = C64::new(w_re, w_im);
            let nr = w_re * wc - w_im * ws;
            w_im = w_re * ws + w_im * wc;
            w_re = nr;
        }
        // Refresh exact sin_cos for large stages to avoid accumulated drift
        if half >= 64 {
            for (k, slot) in tw.iter_mut().take(half).enumerate() {
                let (s, c) = (ang * (k as f64)).sin_cos();
                *slot = C64::new(c, s);
            }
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
    let n = sc.next_usize();
    let m = sc.next_usize();
    let out_len = n + m - 1;
    let sz = out_len.next_power_of_two();

    // 2-FFT squaring trick: z = a + i*b -> Im(IFFT(FFT(z)^2)) / 2 = a * b
    let mut z = vec![C64::new(0.0, 0.0); sz];
    for item in z.iter_mut().take(n) {
        item.re = sc.next_i64() as f64;
    }
    for item in z.iter_mut().take(m) {
        item.im = sc.next_i64() as f64;
    }

    if sz > 1 {
        fft(&mut z, false);
        for c in z.iter_mut() {
            let re = c.re * c.re - c.im * c.im;
            let im = 2.0 * c.re * c.im;
            c.re = re;
            c.im = im;
        }
        fft(&mut z, true);
    } else {
        let re = z[0].re * z[0].re - z[0].im * z[0].im;
        let im = 2.0 * z[0].re * z[0].im;
        z[0] = C64::new(re, im);
    }

    let scale = 0.5 / (sz as f64);
    let mut out = Vec::with_capacity(out_len * 10);
    for (i, c) in z.iter().take(out_len).enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, (c.im * scale).round() as i64);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

