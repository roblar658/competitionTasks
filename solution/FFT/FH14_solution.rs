use std::fmt::Write;
use std::io::{self, Read};

const MOD: u64 = 998_244_353;
const MOD_I: i64 = 998_244_353;

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_u64(&mut self) -> u64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0u64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        val
    }
}

fn sos_zeta_u64(a: &mut [u64], n: usize) {
    let m = 1usize << n;
    for bit in 0..n {
        let step = 1usize << bit;
        let step2 = step << 1;
        let mut base = 0usize;
        while base < m {
            for j in 0..step {
                a[base + step + j] += a[base + j];
            }
            base += step2;
        }
    }
    for x in a.iter_mut() {
        *x %= MOD;
    }
}

fn sos_mobius_i64(a: &mut [i64], n: usize) {
    let m = 1usize << n;
    for bit in 0..n {
        let step = 1usize << bit;
        let step2 = step << 1;
        let mut base = 0usize;
        while base < m {
            for j in 0..step {
                a[base + step + j] -= a[base + j];
            }
            base += step2;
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
    let n = sc.next_u64() as usize;
    let m = 1usize << n;

    let mut f = Vec::with_capacity(m);
    let mut g = Vec::with_capacity(m);
    for _ in 0..m {
        f.push(sc.next_u64() % MOD);
    }
    for _ in 0..m {
        g.push(sc.next_u64() % MOD);
    }

    if n == 1 {
        let h0 = (f[0] * g[0]) % MOD;
        let h1 = (f[0] * g[1] + f[1] * g[0]) % MOD;
        println!("{} {}", h0, h1);
        return;
    }

    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
    for mask in 0..m {
        buckets[mask.count_ones() as usize].push(mask);
    }

    let f0 = f[0];
    let g0 = g[0];
    let mut h = vec![0u64; m];
    h[0] = (f0 * g0) % MOD;
    for &mask in &buckets[1] {
        h[mask] = (f0 * g[mask] + f[mask] * g0) % MOD;
    }
    let mut full_sum = 0u64;
    let full = m - 1;
    for mask in 0..m {
        full_sum += (f[mask] * g[full ^ mask]) % MOD;
        if full_sum >= 16_000_000_000_000_000_000 {
            full_sum %= MOD;
        }
    }
    h[full] = full_sum % MOD;

    if n >= 3 {
        // Only ranks 1..=n-2 need Zeta!
        let r_cnt = n - 2;
        let mut f_hat = vec![vec![0u64; m]; r_cnt];
        let mut g_hat = vec![vec![0u64; m]; r_cnt];
        for k in 1..=(n - 2) {
            let fk = &mut f_hat[k - 1];
            let gk = &mut g_hat[k - 1];
            for &mask in &buckets[k] {
                fk[mask] = f[mask];
                gk[mask] = g[mask];
            }
            sos_zeta_u64(fk, n);
            sos_zeta_u64(gk, n);
        }

        // Ranks 2..=n-1: accumulate up to 13 products in u64 without intermediate mod!
        let mut acc = vec![0u64; m];
        let mut hk = vec![0i64; m];
        for k in 2..n {
            acc.fill(0);
            for i in 1..k {
                let fi = &f_hat[i - 1];
                let gj = &g_hat[k - i - 1];
                for mask in 0..m {
                    acc[mask] += fi[mask] * gj[mask];
                }
            }
            for mask in 0..m {
                hk[mask] = (acc[mask] % MOD) as i64;
            }
            sos_mobius_i64(&mut hk, n);
            for &mask in &buckets[k] {
                let mv = hk[mask].rem_euclid(MOD_I) as u64;
                h[mask] = (mv + f0 * g[mask] + f[mask] * g0) % MOD;
            }
        }
    }

    let mut out = String::with_capacity(m * 11);
    for (i, &v) in h.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", v).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
