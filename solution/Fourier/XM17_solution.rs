use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

#[derive(Clone, Copy)]
struct C64(f64, f64);

impl C64 {
    #[inline]
    fn add(self, o: C64) -> C64 {
        C64(self.0 + o.0, self.1 + o.1)
    }
    #[inline]
    fn sub(self, o: C64) -> C64 {
        C64(self.0 - o.0, self.1 - o.1)
    }
    #[inline]
    fn mul(self, o: C64) -> C64 {
        C64(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    #[inline]
    fn conj(self) -> C64 {
        C64(self.0, -self.1)
    }
}

fn fft_pow2(a: &mut [C64], invert: bool) {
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

    let sign = if invert { 2.0 * PI } else { -2.0 * PI };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign / (len as f64);
        let mut tw = Vec::with_capacity(half);
        for k in 0..half {
            let (s, c) = (ang * (k as f64)).sin_cos();
            tw.push(C64(c, s));
        }
        let mut i = 0usize;
        while i < n {
            for k in 0..half {
                let u = a[i + k];
                let v = a[i + k + half].mul(tw[k]);
                a[i + k] = u.add(v);
                a[i + k + half] = u.sub(v);
            }
            i += len;
        }
        len <<= 1;
    }

    if invert {
        let inv_n = 1.0 / (n as f64);
        for z in a.iter_mut() {
            z.0 *= inv_n;
            z.1 *= inv_n;
        }
    }
}

fn rfft_pow2(v: &[f64]) -> Vec<C64> {
    let n = v.len();
    let h = n >> 1;
    let mut z: Vec<C64> = (0..h).map(|i| C64(v[2 * i], v[2 * i + 1])).collect();
    fft_pow2(&mut z, false);
    let mut out = vec![C64(0.0, 0.0); h + 1];
    out[0] = C64(z[0].0 + z[0].1, 0.0);
    out[h] = C64(z[0].0 - z[0].1, 0.0);
    let ang0 = -2.0 * PI / (n as f64);
    for k in 1..h {
        let zk = z[k];
        let zmc = z[h - k].conj();
        let xe = C64(0.5 * (zk.0 + zmc.0), 0.5 * (zk.1 + zmc.1));
        let diff = zk.sub(zmc);
        // -0.5i * (a + bi) = 0.5*b - 0.5*a*i
        let xo = C64(0.5 * diff.1, -0.5 * diff.0);
        let (s, c) = (ang0 * (k as f64)).sin_cos();
        out[k] = xe.add(C64(c, s).mul(xo));
    }
    out
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let k_top: usize = it.next().unwrap().parse().unwrap();
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(it.next().unwrap().parse::<f64>().unwrap());
    }

    // Makhoul O(N log N) DST-II permutation
    let mut v = vec![0.0f64; n];
    let half_even = (n + 1) >> 1;
    let half_odd = n >> 1;
    for m in 0..half_even {
        v[m] = x[m << 1];
    }
    for m in 0..half_odd {
        v[n - 1 - m] = -x[(m << 1) | 1];
    }

    let mut mags = vec![0.0f64; n];
    let ang0 = -PI / (2.0 * (n as f64));
    let inv_sqrt2 = 0.5_f64.sqrt();

    if n.is_power_of_two() {
        let spec = rfft_pow2(&v);
        let h = n >> 1;
        mags[n - 1] = spec[0].0.abs() * inv_sqrt2;
        for r in 1..h {
            let vr = spec[r];
            let (s1, c1) = (ang0 * (r as f64)).sin_cos();
            mags[r - 1] = (vr.0 * s1 + vr.1 * c1).abs();
            let r2 = n - r;
            let (s2, c2) = (ang0 * (r2 as f64)).sin_cos();
            mags[r2 - 1] = (vr.0 * s2 - vr.1 * c2).abs();
        }
        let vh = spec[h];
        let (sh, ch) = (ang0 * (h as f64)).sin_cos();
        mags[h - 1] = (vh.0 * sh + vh.1 * ch).abs();
    } else {
        // Bluestein Chirp-Z FFT for arbitrary N
        let mut m = 1usize;
        while m < 2 * n - 1 {
            m <<= 1;
        }
        let mut chirp = Vec::with_capacity(n);
        for k in 0..n {
            let ang = -PI * (((k * k) % (2 * n)) as f64) / (n as f64);
            let (s, c) = ang.sin_cos();
            chirp.push(C64(c, s));
        }
        let mut a = vec![C64(0.0, 0.0); m];
        for k in 0..n {
            a[k] = C64(v[k] * chirp[k].0, v[k] * chirp[k].1);
        }
        let mut b = vec![C64(0.0, 0.0); m];
        b[0] = C64(1.0, 0.0);
        for k in 1..n {
            let cc = chirp[k].conj();
            b[k] = cc;
            b[m - k] = cc;
        }
        fft_pow2(&mut a, false);
        fft_pow2(&mut b, false);
        for i in 0..m {
            a[i] = a[i].mul(b[i]);
        }
        fft_pow2(&mut a, true);
        let v0 = a[0].mul(chirp[0]);
        mags[n - 1] = v0.0.abs() * inv_sqrt2;
        for r in 1..n {
            let vr = a[r].mul(chirp[r]);
            let (s, c) = (ang0 * (r as f64)).sin_cos();
            mags[r - 1] = (vr.0 * s + vr.1 * c).abs();
        }
    }

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by(|&a, &b| mags[b].total_cmp(&mags[a]).then_with(|| a.cmp(&b)));

    let mut out = String::with_capacity(k_top * 5);
    for (idx, &k_idx) in order.iter().take(k_top).enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", k_idx);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
