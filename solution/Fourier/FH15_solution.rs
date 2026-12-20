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
    let q_min = sc.next_i64() as usize;
    let q_max = sc.next_i64() as usize;
    let half = n >> 1;

    // 1. Half-size (N/2) real FFT of x
    let mut zr = Vec::with_capacity(half);
    let mut zi = Vec::with_capacity(half);
    for _ in 0..half {
        zr.push(sc.next_i64() as f64);
        zi.push(sc.next_i64() as f64);
    }
    fft_inplace(&mut zr, &mut zi, false);

    let mut l_pow = vec![0.0f64; half + 1];
    let a0 = zr[0] + zi[0];
    let ah = zr[0] - zi[0];
    l_pow[0] = (a0 * a0 + 1.0).ln();
    l_pow[half] = (ah * ah + 1.0).ln();

    let ang_step = -2.0 * PI / (n as f64);
    let mut wc_tbl = vec![0.0f64; half];
    let mut ws_tbl = vec![0.0f64; half];
    wc_tbl[0] = 1.0;
    for k in 1..half {
        let (ws, wc) = (ang_step * (k as f64)).sin_cos();
        wc_tbl[k] = wc;
        ws_tbl[k] = ws;
        let zk_r = zr[k];
        let zk_i = zi[k];
        let zn_r = zr[half - k];
        let zn_i = -zi[half - k];
        let er = 0.5 * (zk_r + zn_r);
        let ei = 0.5 * (zk_i + zn_i);
        let or = 0.5 * (zk_i - zn_i);
        let oi = -0.5 * (zk_r - zn_r);
        let xr = er + (wc * or - ws * oi);
        let xi = ei + (wc * oi + ws * or);
        l_pow[k] = (xr * xr + xi * xi + 1.0).ln();
    }

    // 2. Half-size (N/2) real IFFT of real even L[0..=half]
    let mut pr = vec![0.0f64; half];
    let mut pi = vec![0.0f64; half];
    for k in 0..half {
        let a = l_pow[k];
        let b = l_pow[half - k];
        let diff = a - b;
        pr[k] = (a + b) + diff * ws_tbl[k];
        pi[k] = diff * wc_tbl[k];
    }
    fft_inplace(&mut pr, &mut pi, true);

    let mut best_q = q_min;
    let mut best_v = f64::NEG_INFINITY;
    for q in q_min..=q_max {
        let v = if (q & 1) == 0 { pr[q >> 1] } else { pi[q >> 1] };
        if v > best_v {
            best_v = v;
            best_q = q;
        }
    }
    println!("{}", best_q);
}
