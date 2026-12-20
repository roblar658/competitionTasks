use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const MOD: u64 = 998_244_353;
const G: u64 = 3;
const IMAG: u64 = 911_660_635;
const INV_IMAG: u64 = 86_583_718;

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
    if s >= MOD {
        s - MOD
    } else {
        s
    }
}

#[inline]
fn sub_mod(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        a + MOD - b
    }
}

fn ntt_dif_r4(a: &mut [u64]) {
    let n = a.len();
    let mut len = n;
    let mut tw1 = Vec::with_capacity(n >> 2);
    let mut tw2 = Vec::with_capacity(n >> 2);
    let mut tw3 = Vec::with_capacity(n >> 2);

    while len >= 4 {
        let q = len >> 2;
        let w1 = mod_pow(G, (MOD - 1) / (len as u64));
        let w2 = (w1 * w1) % MOD;
        let w3 = (w2 * w1) % MOD;
        tw1.clear();
        tw2.clear();
        tw3.clear();
        let (mut c1, mut c2, mut c3) = (1u64, 1u64, 1u64);
        for _ in 0..q {
            tw1.push(c1);
            tw2.push(c2);
            tw3.push(c3);
            c1 = (c1 * w1) % MOD;
            c2 = (c2 * w2) % MOD;
            c3 = (c3 * w3) % MOD;
        }
        let q2 = q << 1;
        let q3 = q + q2;
        let mut i = 0usize;
        while i < n {
            for j in 0..q {
                let i0 = i + j;
                let a0 = a[i0];
                let a1 = a[i0 + q];
                let a2 = a[i0 + q2];
                let a3 = a[i0 + q3];
                let t0 = add_mod(a0, a2);
                let t1 = sub_mod(a0, a2);
                let t2 = add_mod(a1, a3);
                let t3 = (sub_mod(a1, a3) * IMAG) % MOD;
                a[i0] = add_mod(t0, t2);
                a[i0 + q] = (sub_mod(t0, t2) * tw2[j]) % MOD;
                a[i0 + q2] = (add_mod(t1, t3) * tw1[j]) % MOD;
                a[i0 + q3] = (sub_mod(t1, t3) * tw3[j]) % MOD;
            }
            i += len;
        }
        len = q;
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

fn intt_dit_r4(a: &mut [u64]) {
    let n = a.len();
    let mut stages = Vec::new();
    let mut len = n;
    while len >= 4 {
        stages.push(len);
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

    let mut tw1 = Vec::with_capacity(n >> 2);
    let mut tw2 = Vec::with_capacity(n >> 2);
    let mut tw3 = Vec::with_capacity(n >> 2);

    for &slen in stages.iter().rev() {
        let q = slen >> 2;
        let w1 = mod_pow(G, MOD - 1 - (MOD - 1) / (slen as u64));
        let w2 = (w1 * w1) % MOD;
        let w3 = (w2 * w1) % MOD;
        tw1.clear();
        tw2.clear();
        tw3.clear();
        let (mut c1, mut c2, mut c3) = (1u64, 1u64, 1u64);
        for _ in 0..q {
            tw1.push(c1);
            tw2.push(c2);
            tw3.push(c3);
            c1 = (c1 * w1) % MOD;
            c2 = (c2 * w2) % MOD;
            c3 = (c3 * w3) % MOD;
        }
        let q2 = q << 1;
        let q3 = q + q2;
        let mut i = 0usize;
        while i < n {
            for j in 0..q {
                let i0 = i + j;
                let a0 = a[i0];
                let a1 = (a[i0 + q] * tw2[j]) % MOD;
                let a2 = (a[i0 + q2] * tw1[j]) % MOD;
                let a3 = (a[i0 + q3] * tw3[j]) % MOD;
                let t0 = add_mod(a0, a1);
                let t1 = sub_mod(a0, a1);
                let t2 = add_mod(a2, a3);
                let t3 = (sub_mod(a2, a3) * INV_IMAG) % MOD;
                a[i0] = add_mod(t0, t2);
                a[i0 + q] = add_mod(t1, t3);
                a[i0 + q2] = sub_mod(t0, t2);
                a[i0 + q3] = sub_mod(t1, t3);
            }
            i += slen;
        }
    }

    let inv_n = mod_pow(n as u64, MOD - 2);
    for x in a.iter_mut() {
        *x = (*x * inv_n) % MOD;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(it.next().unwrap().parse::<u64>().unwrap());
    }
    for _ in 0..n {
        b.push(it.next().unwrap().parse::<u64>().unwrap());
    }

    ntt_dif_r4(&mut a);
    ntt_dif_r4(&mut b);
    for i in 0..n {
        a[i] = (a[i] * b[i]) % MOD;
    }
    intt_dit_r4(&mut a);

    let mut out = String::with_capacity(n * 11);
    for (idx, &v) in a.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
