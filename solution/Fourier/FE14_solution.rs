use std::f64::consts::PI;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }
    #[inline]
    fn skip_ws(&mut self) {
        let b = self.b;
        let len = b.len();
        while self.i < len && b[self.i] <= b' ' {
            self.i += 1;
        }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let b = self.b;
        let len = b.len();
        let mut neg = false;
        if self.i < len && b[self.i] == b'-' {
            neg = true;
            self.i += 1;
        }
        let mut v: i64 = 0;
        while self.i < len && b[self.i] > b' ' {
            v = v * 10 + (b[self.i] - b'0') as i64;
            self.i += 1;
        }
        if neg { -v } else { v }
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
    #[inline]
    fn add(self, o: Self) -> Self {
        Self { re: self.re + o.re, im: self.im + o.im }
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self { re: self.re - o.re, im: self.im - o.im }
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
    #[inline]
    fn norm_sq(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

struct PeasePlan {
    m: usize,
    rev: Vec<usize>,
    stages: Vec<Vec<C64>>,
}

impl PeasePlan {
    fn new(m: usize) -> Self {
        let mut rev = Vec::with_capacity(m);
        rev.push(0);
        let mut bit = m >> 1;
        while bit > 0 {
            let cur_len = rev.len();
            for i in 0..cur_len {
                let v = rev[i] + bit;
                rev.push(v);
            }
            bit >>= 1;
        }
        let half = m >> 1;
        let ang = -2.0 * PI / (m as f64);
        let mut w_base = Vec::with_capacity(half);
        for j in 0..half {
            let (s, c) = (ang * (j as f64)).sin_cos();
            w_base.push(C64::new(c, s));
        }
        let mut stages = Vec::new();
        let mut step = half >> 1;
        while step > 1 {
            let mut ws = Vec::with_capacity(half);
            let mut j = 0;
            while j < half {
                let w = w_base[j];
                for _ in 0..step {
                    ws.push(w);
                }
                j += step;
            }
            stages.push(ws);
            step >>= 1;
        }
        if half >= 2 {
            stages.push(w_base);
        }
        Self { m, rev, stages }
    }

    fn fft(&self, x: &[C64]) -> Vec<C64> {
        let m = self.m;
        let half = m >> 1;
        let mut cur: Vec<C64> = self.rev.iter().map(|&idx| x[idx]).collect();
        let mut nxt = vec![C64::new(0.0, 0.0); m];

        // Stage 0 (twiddles = 1)
        for p in 0..half {
            let u = cur[p << 1];
            let v = cur[(p << 1) | 1];
            nxt[p] = u.add(v);
            nxt[p + half] = u.sub(v);
        }
        std::mem::swap(&mut cur, &mut nxt);

        for ws in &self.stages {
            for p in 0..half {
                let u = cur[p << 1];
                let v = cur[(p << 1) | 1].mul(ws[p]);
                nxt[p] = u.add(v);
                nxt[p + half] = u.sub(v);
            }
            std::mem::swap(&mut cur, &mut nxt);
        }
        cur
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let mut x = Vec::with_capacity(n);
    let mut sum = 0.0f64;
    for _ in 0..n {
        let v = sc.next_i64() as f64;
        sum += v;
        x.push(v);
    }
    let mean = sum / (n as f64);
    for v in &mut x {
        *v -= mean;
    }
    let half = n >> 1;

    if n.is_power_of_two() {
        if half == 1 {
            io::stdout().lock().write_all(b"1\n").unwrap();
            return;
        }
        let mut z = Vec::with_capacity(half);
        for j in 0..half {
            z.push(C64::new(x[j << 1], x[(j << 1) | 1]));
        }
        let plan = PeasePlan::new(half);
        let zf = plan.fft(&z);
        let ang = -2.0 * PI / (n as f64);
        let mut best_k = half;
        let nyq = 2.0 * (zf[0].re - zf[0].im);
        let mut best_p = nyq * nyq;
        for k in 1..half {
            let zk = zf[k];
            let zmk = zf[half - k].conj();
            let (s, c) = (ang * (k as f64)).sin_cos();
            let wk = C64::new(c, s);
            let diff = zk.sub(zmk);
            let t = wk.mul(diff);
            // (zk + zmk) - i * wk * (zk - zmk) = (zk + zmk) + (t.im, -t.re)
            let sum_z = zk.add(zmk);
            let val = C64::new(sum_z.re + t.im, sum_z.im - t.re);
            let p = val.norm_sq();
            if p > best_p {
                best_p = p;
                best_k = k;
            }
        }
        let out = format!("{}\n", best_k);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }

    // Bluestein Chirp-Z using Pease FFT
    let m = (2 * n - 1).next_power_of_two();
    let plan = PeasePlan::new(m);
    let ang = -PI / (n as f64);
    let two_n = 2 * n;
    let mut chirp = Vec::with_capacity(n);
    for j in 0..n {
        let jj = ((j as u64 * j as u64) % (two_n as u64)) as f64;
        let (s, c) = (ang * jj).sin_cos();
        chirp.push(C64::new(c, s));
    }
    let mut a = vec![C64::new(0.0, 0.0); m];
    for j in 0..n {
        a[j] = C64::new(x[j] * chirp[j].re, x[j] * chirp[j].im);
    }
    let mut b = vec![C64::new(0.0, 0.0); m];
    b[0] = C64::new(1.0, 0.0);
    for j in 1..n {
        let cj = chirp[j].conj();
        b[j] = cj;
        b[m - j] = cj;
    }
    let fa = plan.fft(&a);
    let fb = plan.fft(&b);
    let mut ab_conj = Vec::with_capacity(m);
    for j in 0..m {
        ab_conj.push(fa[j].mul(fb[j]).conj());
    }
    let c = plan.fft(&ab_conj);
    let mut best_k = 1usize;
    let mut best_p = -1.0f64;
    for (k, &ck) in c.iter().enumerate().take(half + 1).skip(1) {
        let p = ck.norm_sq();
        if p > best_p {
            best_p = p;
            best_k = k;
        }
    }
    let out = format!("{}\n", best_k);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
