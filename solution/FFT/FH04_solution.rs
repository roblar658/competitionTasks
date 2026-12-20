use std::fmt::Write;
use std::io::{self, Read};

const MOD: u64 = 998_244_353;
const G: u64 = 3;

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

#[inline]
fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
    let mut res = 1u64;
    while exp > 0 {
        if (exp & 1) == 1 {
            res = (res * base) % MOD;
        }
        base = (base * base) % MOD;
        exp >>= 1;
    }
    res
}

fn build_ntt_roots(max_sz: usize) -> (Vec<u32>, Vec<u32>) {
    let mut fwd = vec![0u32; max_sz];
    let mut inv = vec![0u32; max_sz];
    let mut half = 1usize;
    while half < max_sz {
        let len = half << 1;
        let wf = mod_pow(G, (MOD - 1) / (len as u64));
        let wi = mod_pow(wf, MOD - 2);
        let mut cf = 1u64;
        let mut ci = 1u64;
        for k in 0..half {
            fwd[half + k] = cf as u32;
            inv[half + k] = ci as u32;
            cf = (cf * wf) % MOD;
            ci = (ci * wi) % MOD;
        }
        half = len;
    }
    (fwd, inv)
}

fn dif_ntt(a: &mut [u32], fwd: &[u32]) {
    let m = a.len();
    let mut len = m;
    while len >= 2 {
        let half = len >> 1;
        let w = &fwd[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u = a[i + k] as u64;
                let v = a[i + k + half] as u64;
                let mut s = u + v;
                if s >= MOD {
                    s -= MOD;
                }
                let d = if u >= v { u - v } else { u + MOD - v };
                a[i + k] = s as u32;
                a[i + k + half] = ((d * (w[k] as u64)) % MOD) as u32;
            }
            i += len;
        }
        len = half;
    }
}

fn dit_intt(a: &mut [u32], inv: &[u32]) {
    let m = a.len();
    let mut len = 2usize;
    while len <= m {
        let half = len >> 1;
        let w = &inv[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u = a[i + k] as u64;
                let v = ((a[i + k + half] as u64) * (w[k] as u64)) % MOD;
                let mut s = u + v;
                if s >= MOD {
                    s -= MOD;
                }
                let d = if u >= v { u - v } else { u + MOD - v };
                a[i + k] = s as u32;
                a[i + k + half] = d as u32;
            }
            i += len;
        }
        len <<= 1;
    }
    let inv_m = mod_pow(m as u64, MOD - 2);
    for x in a.iter_mut() {
        *x = ((*x as u64 * inv_m) % MOD) as u32;
    }
}

fn poly_inv_quad(a: &[u32], k: usize) -> Vec<u32> {
    let inv0 = mod_pow(a[0] as u64, MOD - 2);
    let mut b = vec![0u32; k];
    b[0] = inv0 as u32;
    for i in 1..k {
        let mut s = 0u64;
        let lim = i.min(a.len() - 1);
        for j in 1..=lim {
            s += (a[j] as u64) * (b[i - j] as u64);
            if s >= 16_000_000_000_000_000_000 {
                s %= MOD;
            }
        }
        s %= MOD;
        let neg_s = if s == 0 { 0 } else { MOD - s };
        b[i] = ((neg_s * inv0) % MOD) as u32;
    }
    b
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_u64() as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push((sc.next_u64() % MOD) as u32);
    }

    let b = if n <= 32 {
        poly_inv_quad(&a, n)
    } else {
        let max_sz = n.next_power_of_two();
        let (fwd, inv) = build_ntt_roots(max_sz);
        let mut b = poly_inv_quad(&a, 32);
        let mut cur = 32usize;
        let mut fa = vec![0u32; max_sz];
        let mut fb = vec![0u32; max_sz];
        let mut e = vec![0u32; max_sz];

        while cur < n {
            let sz = cur << 1;
            let copy_a = sz.min(n);
            fa[..copy_a].copy_from_slice(&a[..copy_a]);
            fa[copy_a..sz].fill(0);
            fb[..cur].copy_from_slice(&b[..cur]);
            fb[cur..sz].fill(0);

            dif_ntt(&mut fa[..sz], &fwd);
            dif_ntt(&mut fb[..sz], &fwd);
            for i in 0..sz {
                fa[i] = (((fa[i] as u64) * (fb[i] as u64)) % MOD) as u32;
            }
            dit_intt(&mut fa[..sz], &inv);

            e[..cur].copy_from_slice(&fa[cur..sz]);
            e[cur..sz].fill(0);
            dif_ntt(&mut e[..sz], &fwd);
            for i in 0..sz {
                e[i] = (((e[i] as u64) * (fb[i] as u64)) % MOD) as u32;
            }
            dit_intt(&mut e[..sz], &inv);

            b.reserve(cur);
            for i in 0..cur {
                let v = e[i];
                b.push(if v == 0 { 0 } else { (MOD as u32) - v });
            }
            cur = sz;
        }
        b.truncate(n);
        b
    };

    let mut out = String::with_capacity(n * 11);
    for (i, &v) in b.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", v).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
