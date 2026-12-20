use std::f64::consts::PI;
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

fn build_roots(m: usize, sign: f64) -> (Vec<f64>, Vec<f64>) {
    let mut rr = vec![0.0f64; m];
    let mut ri = vec![0.0f64; m];
    let mut half = 1usize;
    while half < m {
        let ang = sign * PI / (half as f64);
        for k in 0..half {
            let (s, c) = (ang * (k as f64)).sin_cos();
            rr[half + k] = c;
            ri[half + k] = s;
        }
        half <<= 1;
    }
    (rr, ri)
}

fn dif_fft(ar: &mut [f64], ai: &mut [f64], rr: &[f64], ri: &[f64]) {
    let m = ar.len();
    let mut len = m;
    while len >= 2 {
        let half = len >> 1;
        let wr = &rr[half..len];
        let wi = &ri[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u_r = ar[i + k];
                let u_i = ai[i + k];
                let v_r = ar[i + k + half];
                let v_i = ai[i + k + half];
                ar[i + k] = u_r + v_r;
                ai[i + k] = u_i + v_i;
                let dr = u_r - v_r;
                let di = u_i - v_i;
                let cr = wr[k];
                let ci = wi[k];
                ar[i + k + half] = dr * cr - di * ci;
                ai[i + k + half] = dr * ci + di * cr;
            }
            i += len;
        }
        len = half;
    }
}

fn dit_ifft_prefix(ar: &mut [f64], ai: &mut [f64], rr: &[f64], ri: &[f64], limit: usize) {
    let m = ar.len();
    let mut len = 2usize;
    while len < m {
        let half = len >> 1;
        let wr = &rr[half..len];
        let wi = &ri[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u_r = ar[i + k];
                let u_i = ai[i + k];
                let vr = ar[i + k + half];
                let vi = ai[i + k + half];
                let cr = wr[k];
                let ci = wi[k];
                let tr = vr * cr - vi * ci;
                let ti = vr * ci + vi * cr;
                ar[i + k] = u_r + tr;
                ai[i + k] = u_i + ti;
                ar[i + k + half] = u_r - tr;
                ai[i + k + half] = u_i - ti;
            }
            i += len;
        }
        len <<= 1;
    }
    // Final stage only for k in 1..=limit (all < m/2)
    let half = m >> 1;
    let wr = &rr[half..m];
    let wi = &ri[half..m];
    for k in 1..=limit {
        let u_r = ar[k];
        let u_i = ai[k];
        let vr = ar[k + half];
        let vi = ai[k + half];
        let cr = wr[k];
        let ci = wi[k];
        ar[k] = u_r + (vr * cr - vi * ci);
        ai[k] = u_i + (vr * ci + vi * cr);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    if input.iter().all(|&b| b <= b' ') {
        return;
    }

    let n = sc.next_i64() as usize;
    let half_n = n >> 1;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64() as f64);
    }

    // M >= N + floor(N/2) suffices for k in [1, floor(N/2)]
    let m = (n + half_n).next_power_of_two().max(2);
    let two_n = (n as u64) << 1;
    let scale = PI / (n as f64);

    let mut ch_r = vec![0.0f64; n];
    let mut ch_i = vec![0.0f64; n];
    for k in 0..=half_n {
        let kk = ((k as u64) * (k as u64)) % two_n;
        let (s, c) = ((kk as f64) * scale).sin_cos();
        ch_r[k] = c;
        ch_i[k] = s;
    }
    if (n & 1) == 1 {
        for k in 1..=half_n {
            ch_r[n - k] = -ch_r[k];
            ch_i[n - k] = -ch_i[k];
        }
    } else {
        for k in 1..half_n {
            ch_r[n - k] = ch_r[k];
            ch_i[n - k] = ch_i[k];
        }
    }

    let mut ar = vec![0.0f64; m];
    let mut ai = vec![0.0f64; m];
    for i in 0..n {
        ar[i] = x[i] * ch_r[i];
        ai[i] = -x[i] * ch_i[i];
    }

    let mut br = vec![0.0f64; m];
    let mut bi = vec![0.0f64; m];
    br[0] = 1.0;
    for i in 1..=half_n {
        br[i] = ch_r[i];
        bi[i] = ch_i[i];
    }
    for i in 1..n {
        br[m - i] = ch_r[i];
        bi[m - i] = ch_i[i];
    }

    let (fr, fi) = build_roots(m, -1.0);
    let (ir, ii) = build_roots(m, 1.0);

    dif_fft(&mut ar, &mut ai, &fr, &fi);
    dif_fft(&mut br, &mut bi, &fr, &fi);

    for i in 0..m {
        let a_r = ar[i];
        let a_i = ai[i];
        let b_r = br[i];
        let b_i = bi[i];
        ar[i] = a_r * b_r - a_i * b_i;
        ai[i] = a_r * b_i + a_i * b_r;
    }

    dit_ifft_prefix(&mut ar, &mut ai, &ir, &ii, half_n);

    let mut best_k = 1usize;
    let mut best_sq = -1.0f64;
    for k in 1..=half_n {
        let sq = ar[k] * ar[k] + ai[k] * ai[k];
        if sq > best_sq {
            best_sq = sq;
            best_k = k;
        }
    }
    let best_mag = best_sq.sqrt() / (m as f64);
    println!("{} {}", best_k, best_mag.round() as i64);
}
