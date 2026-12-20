use std::f64::consts::PI;
use std::fmt::Write;
use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn fft_inplace(re: &mut [f64], im: &mut [f64], invert: bool) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if invert { 1.0 } else { -1.0 };
    let mut wr = vec![0.0f64; n >> 1];
    let mut wi = vec![0.0f64; n >> 1];
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign * PI / (half as f64);
        for k in 0..half {
            let (s, c) = (ang * (k as f64)).sin_cos();
            wr[k] = c;
            wi[k] = s;
        }
        let mut i = 0;
        while i < n {
            for k in 0..half {
                let u_r = re[i + k];
                let u_i = im[i + k];
                let vr = re[i + k + half];
                let vi = im[i + k + half];
                let cr = wr[k];
                let ci = wi[k];
                let tr = vr * cr - vi * ci;
                let ti = vr * ci + vi * cr;
                re[i + k] = u_r + tr;
                im[i + k] = u_i + ti;
                re[i + k + half] = u_r - tr;
                im[i + k + half] = u_i - ti;
            }
            i += len;
        }
        len <<= 1;
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let m = n >> 1;

    // 1. Pack real y and h into single complex FFT of size N: z = y + i*h
    let mut zr = Vec::with_capacity(n);
    let mut zi = Vec::with_capacity(n);
    for _ in 0..n {
        zr.push(sc.next_i64() as f64);
    }
    for _ in 0..n {
        zi.push(sc.next_i64() as f64);
    }
    fft_inplace(&mut zr, &mut zi, false);

    // 2. Compute X[k] = Y[k] / H[k] for k = 0..=m using conjugate symmetry
    //    Y = (Z[k] + conj(Z[n-k])) / 2, H = (Z[k] - conj(Z[n-k])) / (2i)
    //    X[k] = i * (Z[k] + conj(Z[n-k])) / (Z[k] - conj(Z[n-k]))
    let mut xr = vec![0.0f64; m + 1];
    let mut xi = vec![0.0f64; m + 1];
    xr[0] = zr[0] / zi[0];
    xr[m] = zr[m] / zi[m];
    for k in 1..m {
        let ar = zr[k];
        let ai = zi[k];
        let br = zr[n - k];
        let bi = -zi[n - k];
        // num = i * (a + b) = (-(ai + bi), ar + br)
        let nr = -(ai + bi);
        let ni = ar + br;
        // den = a - b = (ar - br, ai - bi)
        let dr = ar - br;
        let di = ai - bi;
        let inv_d = 1.0 / (dr * dr + di * di);
        xr[k] = (nr * dr + ni * di) * inv_d;
        xi[k] = (ni * dr - nr * di) * inv_d;
    }

    // 3. Pack real IFFT of length N into single complex IFFT of length m = N/2
    let mut pr = vec![0.0f64; m];
    let mut pi = vec![0.0f64; m];
    let ang_step = -2.0 * PI / (n as f64);
    for k in 0..m {
        let ar = xr[k];
        let ai = xi[k];
        let br = xr[m - k];
        let bi = -xi[m - k];
        // W[k] = (a + b) + (a - b) * complex(sin(ang), cos(ang))
        // where ang = -2*pi*k/n so (w_fwd.imag, w_fwd.real) = (sin(ang), cos(ang))
        let (ws, wc) = (ang_step * (k as f64)).sin_cos();
        let dr = ar - br;
        let di = ai - bi;
        pr[k] = (ar + br) + (dr * ws - di * wc);
        pi[k] = (ai + bi) + (dr * wc + di * ws);
    }
    fft_inplace(&mut pr, &mut pi, true);

    let inv_n = 1.0 / (n as f64);
    let mut out = String::with_capacity(n * 6);
    for k in 0..m {
        if k > 0 {
            out.push(' ');
        }
        let v0 = (pr[k] * inv_n).round() as i64;
        let v1 = (pi[k] * inv_n).round() as i64;
        write!(out, "{} {}", v0, v1).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
