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

#[derive(Clone, Copy)]
struct Cpx {
    re: f64,
    im: f64,
}

impl Cpx {
    #[inline]
    fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    #[inline]
    fn mul(self, o: Self) -> Self {
        Self::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    #[inline]
    fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
    #[inline]
    fn mul_neg_i(self) -> Self {
        Self::new(self.im, -self.re)
    }
}

fn fft_dif_radix4(a: &mut [Cpx], tw_full: &[Cpx], rev: &[usize]) {
    let n = a.len();
    let mut len = n;
    let mut stride = 1usize;
    while len >= 4 {
        let q = len >> 2;
        let q2 = q << 1;
        let q3 = q + q2;
        let mut i = 0usize;
        while i < n {
            for j in 0..q {
                let p = i + j;
                let a0 = a[p];
                let a1 = a[p + q];
                let a2 = a[p + q2];
                let a3 = a[p + q3];
                let t0 = a0.add(a2);
                let t1 = a0.sub(a2);
                let t2 = a1.add(a3);
                let t3 = a1.sub(a3).mul_neg_i();
                let k1 = j * stride;
                a[p] = t0.add(t2);
                a[p + q] = t0.sub(t2).mul(tw_full[k1 << 1]);
                a[p + q2] = t1.add(t3).mul(tw_full[k1]);
                a[p + q3] = t1.sub(t3).mul(tw_full[k1 + (k1 << 1)]);
            }
            i += len;
        }
        len = q;
        stride <<= 2;
    }
    if len == 2 {
        let mut i = 0usize;
        while i < n {
            let u = a[i];
            let v = a[i + 1];
            a[i] = u.add(v);
            a[i + 1] = u.sub(v);
            i += 2;
        }
    }
    for i in 0..n {
        let j = rev[i];
        if i < j {
            a.swap(i, j);
        }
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
    let mut x = Vec::with_capacity(n);
    let mut y = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64() as f64);
    }
    for _ in 0..n {
        y.push(sc.next_i64() as f64);
    }

    let q2 = n >> 1;
    let bits = n.trailing_zeros();
    let shift = 32 - bits;
    let rev: Vec<usize> = (0..n).map(|i| ((i as u32).reverse_bits() >> shift) as usize).collect();

    let two_pi_over_n = 2.0 * PI / (n as f64);
    let q3 = q2 + (n >> 2);
    let mut tw_full = Vec::with_capacity(q3);
    for k in 0..q3 {
        let ang = -two_pi_over_n * (k as f64);
        tw_full.push(Cpx::new(ang.cos(), ang.sin()));
    }

    // 1. Single packed FFT of x + i*y -> U[k] = 4*i*C[k]
    let mut z: Vec<Cpx> = (0..n).map(|i| Cpx::new(x[i], y[i])).collect();
    fft_dif_radix4(&mut z, &tw_full, &rev);

    let c_nyq = 4.0 * z[q2].re * z[q2].im;
    let mut u_pos = Vec::with_capacity(q2 - 1);
    for k in 1..q2 {
        let zp = z[k];
        let zn = z[n - k];
        let lhs = zp.conj().add(zn);
        let rhs = zp.sub(zn.conj());
        u_pos.push(lhs.mul(rhs));
    }

    // 2. Single packed forward FFT computing entire 2N coarse cross-correlation
    let mut h = vec![Cpx::new(0.0, 0.0); n];
    h[q2] = Cpx::new(0.0, c_nyq);
    let pi_over_n = PI / (n as f64);
    for k in 1..q2 {
        let ang = pi_over_n * (k as f64);
        let rot = Cpx::new(ang.sin(), -ang.cos());
        let uk = u_pos[k - 1];
        let vk = uk.mul(rot);
        h[n - k] = vk.add(uk);
        h[k] = vk.sub(uk).conj();
    }
    fft_dif_radix4(&mut h, &tw_full, &rev);

    let m_size = n << 1;
    let mut coarse = vec![0.0f64; m_size];
    let mut max_val = f64::NEG_INFINITY;
    for i in 0..n {
        let v0 = h[i].im;
        let v1 = h[i].re;
        coarse[i << 1] = v0;
        coarse[(i << 1) | 1] = v1;
        if v0 > max_val {
            max_val = v0;
        }
        if v1 > max_val {
            max_val = v1;
        }
    }

    if max_val <= 0.0 {
        println!("0");
        return;
    }

    let thresh = max_val * 0.65;
    let mut candidates: Vec<(f64, usize)> = Vec::new();
    for idx in 0..m_size {
        let vc = coarse[idx];
        if vc >= thresh {
            let vl = coarse[if idx == 0 { m_size - 1 } else { idx - 1 }];
            let vr = coarse[if idx + 1 == m_size { 0 } else { idx + 1 }];
            if vc >= vl && vc >= vr {
                candidates.push((vc, idx));
            }
        }
    }
    let multi = candidates.len() > 1;
    if multi {
        candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    }

    // 3. Safeguarded secant refinement on R'(tau) = 0
    let ku_pos: Vec<Cpx> = u_pos
        .iter()
        .enumerate()
        .map(|(i, &u)| {
            let kf = (i + 1) as f64;
            Cpx::new(u.re * kf, u.im * kf)
        })
        .collect();

    let half_pi_over_n = 0.5 * PI / (n as f64);
    let q2_f = q2 as f64;
    let mut best_val = f64::NEG_INFINITY;
    let mut best_tau = 0.0f64;

    for &(_, idx) in candidates.iter().take(8) {
        let mut lo = (idx as f64 - 1.0) * 0.5;
        let mut hi = (idx as f64 + 1.0) * 0.5;

        let vl = coarse[if idx == 0 { m_size - 1 } else { idx - 1 }];
        let vc = coarse[idx];
        let vr = coarse[if idx + 1 == m_size { 0 } else { idx + 1 }];
        let denom = vl - 2.0 * vc + vr;
        let mut tau = if denom < -1e-12 {
            let offset = 0.5 * (vl - vr) / denom;
            if (-0.5..=0.5).contains(&offset) {
                (idx as f64 + offset) * 0.5
            } else {
                (idx as f64) * 0.5
            }
        } else {
            (idx as f64) * 0.5
        };

        let mut prev_tau = 0.0f64;
        let mut prev_dr = 0.0f64;
        let mut has_prev = false;

        for _ in 0..16 {
            let theta = two_pi_over_n * tau;
            let (st, ct) = theta.sin_cos();
            let mut wr = ct;
            let mut wi = st;
            let mut acc = 0.0f64;
            for &ku in &ku_pos {
                acc += ku.re * wr - ku.im * wi;
                let nwr = wr * ct - wi * st;
                let nwi = wr * st + wi * ct;
                wr = nwr;
                wi = nwi;
            }
            let dr = 2.0 * acc - q2_f * c_nyq * (PI * tau).sin();
            if dr > 0.0 {
                lo = tau;
            } else if dr < 0.0 {
                hi = tau;
            } else {
                break;
            }

            let nxt = if has_prev {
                let dt = tau - prev_tau;
                let dd = dr - prev_dr;
                if dd * dt < 0.0 {
                    let cand = tau - dr * (dt / dd);
                    if cand > lo && cand < hi {
                        cand
                    } else {
                        0.5 * (lo + hi)
                    }
                } else {
                    0.5 * (lo + hi)
                }
            } else if denom < -1e-12 {
                let cand = tau - half_pi_over_n * (dr / denom);
                if cand > lo && cand < hi {
                    cand
                } else {
                    0.5 * (lo + hi)
                }
            } else {
                0.5 * (lo + hi)
            };

            if (nxt - tau).abs() < 1e-6 {
                tau = nxt;
                break;
            }
            prev_tau = tau;
            prev_dr = dr;
            has_prev = true;
            tau = nxt;
        }

        if !multi {
            best_tau = tau;
            break;
        }

        let theta = two_pi_over_n * tau;
        let (st, ct) = theta.sin_cos();
        let mut wr = ct;
        let mut wi = st;
        let mut acc = 0.0f64;
        for &u in &u_pos {
            acc += u.re * wi + u.im * wr;
            let nwr = wr * ct - wi * st;
            let nwi = wr * st + wi * ct;
            wr = nwr;
            wi = nwi;
        }
        let val = 2.0 * acc + c_nyq * (PI * tau).cos();
        if val > best_val {
            best_val = val;
            best_tau = tau;
        }
    }

    let ans = ((100.0 * best_tau).round() as i64).rem_euclid((100 * n) as i64);
    println!("{}", ans);
}
