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
    fn mul(self, o: Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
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
                let v = a[i + k + half].mul(tw[k]);
                a[i + k] = C64::new(u.re + v.re, u.im + v.im);
                a[i + k + half] = C64::new(u.re - v.re, u.im - v.im);
            }
            i += len;
        }
        len <<= 1;
    }
    if invert {
        let inv_n = 1.0 / (n as f64);
        for c in a.iter_mut() {
            c.re *= inv_n;
            c.im *= inv_n;
        }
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
    let k = sc.next_i64() as usize;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64() as f64);
    }

    // Makhoul O(N log N) DCT-II via Radix-2 FFT (power-of-2) or Bluestein FFT (general N)
    let mut v = Vec::with_capacity(n);
    let mut idx = 0;
    while idx < n {
        v.push(x[idx]);
        idx += 2;
    }
    let mut odd_idx = if n & 1 == 0 { n - 1 } else { n - 2 };
    loop {
        v.push(x[odd_idx]);
        if odd_idx < 2 {
            break;
        }
        odd_idx -= 2;
    }

    let step_ang = -0.5 * PI / (n as f64);
    let mut mags = vec![0.0_f64; n];

    if n.is_power_of_two() {
        let mut a: Vec<C64> = v.iter().map(|&val| C64::new(val, 0.0)).collect();
        fft(&mut a, false);
        for (j, slot) in mags.iter_mut().enumerate() {
            let (s, c) = (step_ang * (j as f64)).sin_cos();
            let re = a[j].re * c - a[j].im * s;
            *slot = re.abs();
        }
    } else {
        let m = (2 * n - 1).next_power_of_two();
        let two_n = 2 * n;
        let sc_ang = PI / (n as f64);
        let mut chirp = Vec::with_capacity(n);
        for j in 0..n {
            let (s, c) = ((((j * j) % two_n) as f64) * sc_ang).sin_cos();
            chirp.push(C64::new(c, s));
        }

        let mut a = vec![C64::new(0.0, 0.0); m];
        let mut b = vec![C64::new(0.0, 0.0); m];
        for j in 0..n {
            let cc = chirp[j].conj();
            a[j] = C64::new(v[j] * cc.re, v[j] * cc.im);
            b[j] = chirp[j];
        }
        for j in 1..n {
            b[m - j] = chirp[j];
        }

        fft(&mut a, false);
        fft(&mut b, false);
        for i in 0..m {
            a[i] = a[i].mul(b[i]);
        }
        fft(&mut a, true);

        for (j, slot) in mags.iter_mut().enumerate() {
            let (s, c) = (step_ang * (j as f64)).sin_cos();
            let tw = chirp[j].conj().mul(C64::new(c, s));
            let val = a[j].mul(tw);
            *slot = val.re.abs();
        }
    }

    mags[0] *= 0.5_f64.sqrt();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| mags[j].total_cmp(&mags[i]).then_with(|| i.cmp(&j)));

    let mut out = String::with_capacity(k * 5);
    use std::fmt::Write as _;
    for (pos, &freq) in order.iter().take(k).enumerate() {
        if pos > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", freq);
    }
    out.push('\n');
    io::stdout().write_all(out.as_bytes()).unwrap();
}

