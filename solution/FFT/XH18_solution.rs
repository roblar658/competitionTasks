use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const MOD: u64 = 998_244_353;
const G: u64 = 3;
const IMAG: u64 = 911_660_635;
const INV_IMAG: u64 = 86_583_718;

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
    base %= MOD;
    while exp > 0 {
        if (exp & 1) == 1 {
            res = (res * base) % MOD;
        }
        base = (base * base) % MOD;
        exp >>= 1;
    }
    res
}

#[inline]
fn add_mod(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= MOD { s - MOD } else { s }
}

#[inline]
fn sub_mod(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + MOD - b }
}

struct NttTables {
    // Indexed by log2(len), storing (tw1, tw2, tw3) for len >= 4
    fwd: Vec<(Vec<u64>, Vec<u64>, Vec<u64>)>,
    inv: Vec<(Vec<u64>, Vec<u64>, Vec<u64>)>,
}

impl NttTables {
    fn new(max_log: usize) -> Self {
        let mut fwd = vec![(Vec::new(), Vec::new(), Vec::new()); max_log + 1];
        let mut inv = vec![(Vec::new(), Vec::new(), Vec::new()); max_log + 1];
        for lg in 2..=max_log {
            let len = 1usize << lg;
            let q = len >> 2;

            let w1 = mod_pow(G, (MOD - 1) / (len as u64));
            let w2 = (w1 * w1) % MOD;
            let w3 = (w2 * w1) % MOD;
            let mut f1 = Vec::with_capacity(q);
            let mut f2 = Vec::with_capacity(q);
            let mut f3 = Vec::with_capacity(q);
            let (mut c1, mut c2, mut c3) = (1u64, 1u64, 1u64);
            for _ in 0..q {
                f1.push(c1);
                f2.push(c2);
                f3.push(c3);
                c1 = (c1 * w1) % MOD;
                c2 = (c2 * w2) % MOD;
                c3 = (c3 * w3) % MOD;
            }
            fwd[lg] = (f1, f2, f3);

            let iw1 = mod_pow(G, MOD - 1 - (MOD - 1) / (len as u64));
            let iw2 = (iw1 * iw1) % MOD;
            let iw3 = (iw2 * iw1) % MOD;
            let mut i1 = Vec::with_capacity(q);
            let mut i2 = Vec::with_capacity(q);
            let mut i3 = Vec::with_capacity(q);
            let (mut d1, mut d2, mut d3) = (1u64, 1u64, 1u64);
            for _ in 0..q {
                i1.push(d1);
                i2.push(d2);
                i3.push(d3);
                d1 = (d1 * iw1) % MOD;
                d2 = (d2 * iw2) % MOD;
                d3 = (d3 * iw3) % MOD;
            }
            inv[lg] = (i1, i2, i3);
        }
        Self { fwd, inv }
    }

    fn ntt_dif(&self, a: &mut [u64]) {
        let n = a.len();
        let mut len = n;
        let mut lg = n.trailing_zeros() as usize;
        while len >= 4 {
            let q = len >> 2;
            let q2 = q << 1;
            let q3 = q + q2;
            let (ref tw1, ref tw2, ref tw3) = self.fwd[lg];
            let mut i = 0usize;
            while i < n {
                for j in 0..q {
                    let p = i + j;
                    let a0 = a[p];
                    let a1 = a[p + q];
                    let a2 = a[p + q2];
                    let a3 = a[p + q3];
                    let t0 = add_mod(a0, a2);
                    let t1 = sub_mod(a0, a2);
                    let t2 = add_mod(a1, a3);
                    let t3 = (sub_mod(a1, a3) * IMAG) % MOD;
                    a[p] = add_mod(t0, t2);
                    a[p + q] = (sub_mod(t0, t2) * tw2[j]) % MOD;
                    a[p + q2] = (add_mod(t1, t3) * tw1[j]) % MOD;
                    a[p + q3] = (sub_mod(t1, t3) * tw3[j]) % MOD;
                }
                i += len;
            }
            len = q;
            lg -= 2;
        }
        if len == 2 {
            let mut i = 0usize;
            while i < n {
                let u = a[i];
                let v = a[i + 1];
                a[i] = add_mod(u, v);
                a[i + 1] = sub_mod(u, v);
                i += 2;
            }
        }
    }

    fn intt_dit(&self, a: &mut [u64]) {
        let n = a.len();
        let mut stages = [0usize; 16];
        let mut scnt = 0usize;
        let mut len = n;
        while len >= 4 {
            stages[scnt] = len;
            scnt += 1;
            len >>= 2;
        }
        if len == 2 {
            let mut i = 0usize;
            while i < n {
                let u = a[i];
                let v = a[i + 1];
                a[i] = add_mod(u, v);
                a[i + 1] = sub_mod(u, v);
                i += 2;
            }
        }
        for s_idx in (0..scnt).rev() {
            let slen = stages[s_idx];
            let lg = slen.trailing_zeros() as usize;
            let q = slen >> 2;
            let q2 = q << 1;
            let q3 = q + q2;
            let (ref tw1, ref tw2, ref tw3) = self.inv[lg];
            let mut i = 0usize;
            while i < n {
                for j in 0..q {
                    let p = i + j;
                    let a0 = a[p];
                    let a1 = (a[p + q] * tw2[j]) % MOD;
                    let a2 = (a[p + q2] * tw1[j]) % MOD;
                    let a3 = (a[p + q3] * tw3[j]) % MOD;
                    let t0 = add_mod(a0, a1);
                    let t1 = sub_mod(a0, a1);
                    let t2 = add_mod(a2, a3);
                    let t3 = (sub_mod(a2, a3) * INV_IMAG) % MOD;
                    a[p] = add_mod(t0, t2);
                    a[p + q] = add_mod(t1, t3);
                    a[p + q2] = sub_mod(t0, t2);
                    a[p + q3] = sub_mod(t1, t3);
                }
                i += slen;
            }
        }
        let inv_n = mod_pow(n as u64, MOD - 2);
        for v in a.iter_mut() {
            *v = (*v * inv_n) % MOD;
        }
    }

    fn poly_mul_trunc(&self, a: &[u64], b: &[u64], limit: usize) -> Vec<u64> {
        let la = a.len().min(limit);
        let lb = b.len().min(limit);
        if la == 0 || lb == 0 {
            return vec![0u64; limit];
        }
        let sz = (la + lb - 1).next_power_of_two();
        let mut fa = vec![0u64; sz];
        let mut fb = vec![0u64; sz];
        fa[..la].copy_from_slice(&a[..la]);
        fb[..lb].copy_from_slice(&b[..lb]);
        if sz > 1 {
            self.ntt_dif(&mut fa);
            self.ntt_dif(&mut fb);
            for i in 0..sz {
                fa[i] = (fa[i] * fb[i]) % MOD;
            }
            self.intt_dit(&mut fa);
        } else {
            fa[0] = (fa[0] * fb[0]) % MOD;
        }
        fa.resize(limit, 0);
        fa
    }

    fn poly_inv(&self, b: &[u64], n: usize) -> Vec<u64> {
        // Size-2m cyclic-wrap Newton-Raphson polynomial inverse
        let mut g = Vec::with_capacity(n);
        g.push(mod_pow(b[0], MOD - 2));
        let mut m = 1usize;
        let lb = b.len();
        let mut fa = Vec::new();
        let mut fg = Vec::new();
        while m < n {
            let sz = m << 1;
            fa.clear();
            fa.resize(sz, 0);
            let b_take = lb.min(sz);
            fa[..b_take].copy_from_slice(&b[..b_take]);

            fg.clear();
            fg.resize(sz, 0);
            fg[..m].copy_from_slice(&g[..m]);

            self.ntt_dif(&mut fa);
            self.ntt_dif(&mut fg);
            for i in 0..sz {
                fa[i] = (fa[i] * fg[i]) % MOD;
            }
            self.intt_dit(&mut fa);

            // Cyclic wrap-around leaves fa[m..sz] exact!
            for v in fa[..m].iter_mut() {
                *v = 0;
            }
            self.ntt_dif(&mut fa);
            for i in 0..sz {
                fa[i] = (fa[i] * fg[i]) % MOD;
            }
            self.intt_dit(&mut fa);

            let take = m.min(n - m);
            for i in 0..take {
                let v = fa[m + i];
                g.push(if v == 0 { 0 } else { MOD - v });
            }
            m = sz;
        }
        g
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
    let m = sc.next_u64() as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_u64());
    }
    let mut b = Vec::with_capacity(m);
    for _ in 0..m {
        b.push(sc.next_u64());
    }

    let l_len = n - m + 1;
    let (q, r) = if m == 1 {
        let inv = mod_pow(b[0], MOD - 2);
        let q: Vec<u64> = a.iter().map(|&v| (v * inv) % MOD).collect();
        (q, vec![0u64])
    } else if m <= 32 || l_len <= 32 {
        let inv_lead = mod_pow(b[m - 1], MOD - 2);
        let mut rem = a.clone();
        let mut q = vec![0u64; l_len];
        let mm1 = m - 1;
        for i in (mm1..n).rev() {
            let coef = (rem[i] * inv_lead) % MOD;
            let base = i - mm1;
            q[base] = coef;
            if coef != 0 {
                for j in 0..mm1 {
                    let sub = (coef * b[j]) % MOD;
                    rem[base + j] = sub_mod(rem[base + j], sub);
                }
            }
        }
        (q, rem[..mm1].to_vec())
    } else {
        let max_sz = (2 * l_len.max(m - 1)).next_power_of_two();
        let max_log = max_sz.trailing_zeros() as usize;
        let tables = NttTables::new(max_log);

        let a_rev: Vec<u64> = a.iter().rev().take(l_len).copied().collect();
        let b_rev: Vec<u64> = b.iter().rev().copied().collect();
        let b_rev_inv = tables.poly_inv(&b_rev, l_len);
        let q_rev = tables.poly_mul_trunc(&a_rev, &b_rev_inv, l_len);
        let q: Vec<u64> = q_rev.into_iter().rev().collect();

        let mm1 = m - 1;
        let qb = tables.poly_mul_trunc(&q[..q.len().min(mm1)], &b[..mm1], mm1);
        let mut r = Vec::with_capacity(mm1);
        for i in 0..mm1 {
            r.push(sub_mod(a[i], qb[i]));
        }
        (q, r)
    };

    let mut out = String::with_capacity((q.len() + r.len()) * 11 + 4);
    for (i, &v) in q.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    for (i, &v) in r.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
