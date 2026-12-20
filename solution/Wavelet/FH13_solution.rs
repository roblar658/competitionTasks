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

fn fft_normal(re: &mut [f64], im: &mut [f64]) {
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
    let mut wr = vec![0.0f64; n >> 1];
    let mut wi = vec![0.0f64; n >> 1];
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = -PI / (half as f64);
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

#[inline]
fn bit_reverse(mut x: usize, bits: u32) -> usize {
    let mut res = 0usize;
    for _ in 0..bits {
        res = (res << 1) | (x & 1);
        x >>= 1;
    }
    res
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let s_cnt = sc.next_i64() as usize;
    let mut scales = Vec::with_capacity(s_cnt);
    for _ in 0..s_cnt {
        scales.push(sc.next_i64() as usize);
    }
    let half = n >> 1;
    let bits = n.trailing_zeros();

    // 1. Real FFT of x via half-size N/2 complex FFT -> exact X[0..=half]
    let mut zr = Vec::with_capacity(half);
    let mut zi = Vec::with_capacity(half);
    for _ in 0..half {
        zr.push(sc.next_i64() as f64);
        zi.push(sc.next_i64() as f64);
    }
    fft_normal(&mut zr, &mut zi);

    let mut xr = vec![0.0f64; half + 1];
    let mut xi = vec![0.0f64; half + 1];
    xr[0] = zr[0] + zi[0];
    xr[half] = zr[0] - zi[0];
    let ang_n = -2.0 * PI / (n as f64);
    for k in 1..half {
        let (ws, wc) = (ang_n * (k as f64)).sin_cos();
        let zk_r = zr[k];
        let zk_i = zi[k];
        let zn_r = zr[half - k];
        let zn_i = -zi[half - k];
        // even = 0.5 * (zk + zn), odd = -0.5i * (zk - zn) = 0.5 * ((zk_i - zn_i), -(zk_r - zn_r))
        let er = 0.5 * (zk_r + zn_r);
        let ei = 0.5 * (zk_i + zn_i);
        let or = 0.5 * (zk_i - zn_i);
        let oi = -0.5 * (zk_r - zn_r);
        xr[k] = er + (wc * or - ws * oi);
        xi[k] = ei + (wc * oi + ws * or);
    }

    // Precompute DIF (+angle) root table for all stages of length N
    let mut inv_r = vec![0.0f64; n];
    let mut inv_i = vec![0.0f64; n];
    let mut h_len = 1usize;
    while h_len < n {
        let ang = PI / (h_len as f64);
        for k in 0..h_len {
            let (s, c) = (ang * (k as f64)).sin_cos();
            inv_r[h_len + k] = c;
            inv_i[h_len + k] = s;
        }
        h_len <<= 1;
    }

    let two_pi_n = 2.0 * PI / (n as f64);
    let mut ar = vec![0.0f64; n];
    let mut ai = vec![0.0f64; n];
    let mut peaks = Vec::with_capacity(s_cnt);

    for &sc_val in &scales {
        let step_w = (sc_val as f64) * two_pi_n;
        let m_lo = (((6.0 - 10.0) / step_w).floor() as isize).max(1) as usize;
        let m_hi = ((((6.0 + 10.0) / step_w).ceil() as isize) as usize).min(half);

        // Stage 1 DIF (+angle) with prod[0] == 0 and prod[half+1..] == 0!
        ar[..n].fill(0.0);
        ai[..n].fill(0.0);
        let wr0 = &inv_r[half..n];
        let wi0 = &inv_i[half..n];
        let end_lo = m_hi.min(half - 1);
        for m in m_lo..=end_lo {
            let d = (m as f64) * step_w - 6.0;
            let psi = (-0.5 * d * d).exp();
            let ur = xr[m] * psi;
            let ui = xi[m] * psi;
            ar[m] = ur;
            ai[m] = ui;
            let cr = wr0[m];
            let ci = wi0[m];
            ar[m + half] = ur * cr - ui * ci;
            ai[m + half] = ur * ci + ui * cr;
        }
        if m_hi >= half {
            let d = (half as f64) * step_w - 6.0;
            let psi = (-0.5 * d * d).exp();
            let vr = xr[half] * psi;
            let vi = xi[half] * psi;
            ar[0] = vr;
            ai[0] = vi;
            ar[half] = -vr;
            ai[half] = -vi;
        }

        // Remaining DIF stages (len = half down to 2) -> bit-reversed output!
        let mut len = half;
        while len >= 2 {
            let h2 = len >> 1;
            let wr = &inv_r[h2..len];
            let wi = &inv_i[h2..len];
            let mut i = 0;
            while i < n {
                for k in 0..h2 {
                    let u_r = ar[i + k];
                    let u_i = ai[i + k];
                    let v_r = ar[i + k + h2];
                    let v_i = ai[i + k + h2];
                    ar[i + k] = u_r + v_r;
                    ai[i + k] = u_i + v_i;
                    let dr = u_r - v_r;
                    let di = u_i - v_i;
                    let cr = wr[k];
                    let ci = wi[k];
                    ar[i + k + h2] = dr * cr - di * ci;
                    ai[i + k + h2] = dr * ci + di * cr;
                }
                i += len;
            }
            len = h2;
        }

        // Argmax directly in bit-reversed order, then bit-reverse ONLY the winner!
        let mut best_br = 0usize;
        let mut best_sq = -1.0f64;
        for k in 0..n {
            let sq = ar[k] * ar[k] + ai[k] * ai[k];
            if sq > best_sq {
                best_sq = sq;
                best_br = k;
            }
        }
        peaks.push(bit_reverse(best_br, bits));
    }

    let mut out = String::new();
    for (i, &p) in peaks.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", p).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
