use std::io::{self, Read, Write};

const MOD: u64 = 998_244_353;
const G: u64 = 3;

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

fn build_roots(sz: usize) -> (Vec<u32>, Vec<u32>) {
    let mut fwd = vec![0u32; sz];
    let mut inv = vec![0u32; sz];
    let mut half = 1usize;
    while half < sz {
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

fn to_base100(bytes: &[u8]) -> Vec<u32> {
    let mut limbs = Vec::with_capacity((bytes.len() + 1) >> 1);
    let mut idx = bytes.len();
    while idx >= 2 {
        let v = ((bytes[idx - 2] - b'0') as u32) * 10 + ((bytes[idx - 1] - b'0') as u32);
        limbs.push(v);
        idx -= 2;
    }
    if idx == 1 {
        limbs.push((bytes[0] - b'0') as u32);
    }
    limbs
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let a_str = match it.next() {
        Some(s) => s,
        None => return,
    };
    let b_str = it.next().unwrap();

    if a_str == "0" || b_str == "0" {
        println!("0");
        return;
    }
    if a_str.len() <= 18 && b_str.len() <= 18 {
        let av: u128 = a_str.parse().unwrap();
        let bv: u128 = b_str.parse().unwrap();
        println!("{}", av * bv);
        return;
    }

    let la = to_base100(a_str.as_bytes());
    let lb = to_base100(b_str.as_bytes());
    let need = la.len() + lb.len() - 1;
    let sz = need.next_power_of_two();

    let mut fa = vec![0u32; sz];
    let mut fb = vec![0u32; sz];
    fa[..la.len()].copy_from_slice(&la);
    fb[..lb.len()].copy_from_slice(&lb);

    let (fwd, inv) = build_roots(sz);
    dif_ntt(&mut fa, &fwd);
    dif_ntt(&mut fb, &fwd);
    for i in 0..sz {
        fa[i] = (((fa[i] as u64) * (fb[i] as u64)) % MOD) as u32;
    }
    dit_intt(&mut fa, &inv);

    let mut out_limbs = Vec::with_capacity(need + 4);
    let mut carry = 0u64;
    for &v in &fa[..need] {
        let s = (v as u64) + carry;
        out_limbs.push((s % 100) as u8);
        carry = s / 100;
    }
    while carry > 0 {
        out_limbs.push((carry % 100) as u8);
        carry /= 100;
    }
    while out_limbs.len() > 1 && *out_limbs.last().unwrap() == 0 {
        out_limbs.pop();
    }

    let mut buf = Vec::with_capacity(out_limbs.len() * 2 + 1);
    let top = *out_limbs.last().unwrap();
    if top >= 10 {
        buf.push(b'0' + (top / 10));
        buf.push(b'0' + (top % 10));
    } else {
        buf.push(b'0' + top);
    }
    for &d in out_limbs[..out_limbs.len() - 1].iter().rev() {
        buf.push(b'0' + (d / 10));
        buf.push(b'0' + (d % 10));
    }
    buf.push(b'\n');
    io::stdout().write_all(&buf).unwrap();
}
