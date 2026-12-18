use std::io::{self, Read};

const MOD: u64 = 998_244_353;
const PRIMITIVE_ROOT: u64 = 3;

#[inline]
fn base_idx(b: u8) -> usize {
    match b {
        b'A' => 0,
        b'C' => 1,
        b'G' => 2,
        _ => 3,
    }
}

fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
    let mut res = 1u64;
    while exp > 0 {
        if exp & 1 != 0 {
            res = res * base % MOD;
        }
        base = base * base % MOD;
        exp >>= 1;
    }
    res
}

#[inline]
fn rotr1(v: &mut [u64], top_bit: u32) {
    let lsb = v[0] & 1;
    let mut carry = 0u64;
    for w in v.iter_mut().rev() {
        let next_carry = *w & 1;
        *w = (*w >> 1) | (carry << 63);
        carry = next_carry;
    }
    if lsb != 0 {
        let last = v.len() - 1;
        v[last] |= 1u64 << top_bit;
    }
}

fn solve_bitpack(n: usize, s: &[u8], t: &[u8]) {
    let words = (n + 63) / 64;
    let top_bit = ((n - 1) & 63) as u32;

    let mut s0 = vec![0u64; words];
    let mut s1 = vec![0u64; words];
    let mut t0 = vec![0u64; words];
    let mut t1 = vec![0u64; words];

    for (i, &b) in s.iter().enumerate() {
        let w = i >> 6;
        let bit = 1u64 << (i & 63);
        if b == b'C' || b == b'T' {
            s0[w] |= bit;
        }
        if b == b'G' || b == b'T' {
            s1[w] |= bit;
        }
    }
    for (i, &b) in t.iter().enumerate() {
        let w = i >> 6;
        let bit = 1u64 << (i & 63);
        if b == b'C' || b == b'T' {
            t0[w] |= bit;
        }
        if b == b'G' || b == b'T' {
            t1[w] |= bit;
        }
    }

    let half = n >> 1;
    let mut best_mis = n + 1;
    let mut best_d = 0usize;

    for d in 0..n {
        let mut check_full = best_mis > half;
        if !check_full {
            let mut c0 = 0usize;
            for i in 0..words {
                c0 += (s0[i] ^ t0[i]).count_ones() as usize;
            }
            check_full = c0 < best_mis;
        }

        if check_full {
            let mut m = 0usize;
            for i in 0..words {
                m += ((s0[i] ^ t0[i]) | (s1[i] ^ t1[i])).count_ones() as usize;
            }
            if m < best_mis {
                best_mis = m;
                best_d = d;
                if m == 0 {
                    break;
                }
            }
        }

        if d + 1 < n {
            rotr1(&mut t0, top_bit);
            rotr1(&mut t1, top_bit);
        }
    }

    println!("{} {}", n - best_mis, best_d);
}

fn ntt(a: &mut [u32], roots: &[u32]) {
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

    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let r = &roots[half..len];
        for chunk in a.chunks_exact_mut(len) {
            let (lo, hi) = chunk.split_at_mut(half);
            for ((u_ref, v_ref), &w) in lo.iter_mut().zip(hi.iter_mut()).zip(r.iter()) {
                let u = *u_ref as u64;
                let v = (*v_ref as u64 * w as u64) % MOD;
                let mut x = u + v;
                if x >= MOD {
                    x -= MOD;
                }
                let mut y = u + MOD - v;
                if y >= MOD {
                    y -= MOD;
                }
                *u_ref = x as u32;
                *v_ref = y as u32;
            }
        }
        len <<= 1;
    }
}

fn solve_fnt(n: usize, s: &[u8], t: &[u8]) {
    let mut cnt_s = [0usize; 4];
    let mut cnt_t = [0usize; 4];
    for &b in s {
        cnt_s[base_idx(b)] += 1;
    }
    for &b in t {
        cnt_t[base_idx(b)] += 1;
    }

    let common: Vec<usize> = (0..4).filter(|&c| cnt_s[c] > 0 && cnt_t[c] > 0).collect();
    if common.is_empty() {
        println!("0 0");
        return;
    }

    let (pairs, mult, offset): (Vec<u8>, i64, i64) = if common.len() == 4 {
        let pivot = (0..4).min_by_key(|&c| cnt_s[c] + cnt_t[c]).unwrap();
        let p = (0..4)
            .filter(|&c| c != pivot)
            .map(|c| (1u8 << pivot) | (1u8 << c))
            .collect();
        (p, 1, -((cnt_s[pivot] + cnt_t[pivot]) as i64))
    } else if common.len() == 2
        && cnt_s[common[0]] + cnt_s[common[1]] == n
        && cnt_t[common[0]] + cnt_t[common[1]] == n
    {
        let c0 = common[0];
        (
            vec![1u8 << c0],
            2,
            n as i64 - cnt_s[c0] as i64 - cnt_t[c0] as i64,
        )
    } else {
        (common.iter().map(|&c| 1u8 << c).collect(), 1, 0)
    };

    let m = (2 * n - 1).next_power_of_two();
    let mut roots = vec![1u32; m];
    let mut len = 2usize;
    while len <= m {
        let half = len >> 1;
        let wlen = mod_pow(PRIMITIVE_ROOT, (MOD - 1) / len as u64);
        let mut w = 1u64;
        for k in 0..half {
            roots[half + k] = w as u32;
            w = w * wlen % MOD;
        }
        len <<= 1;
    }

    let mut acc = vec![0u64; m];
    let mut fa = vec![0u32; m];
    let mut fb = vec![0u32; m];

    for mask in pairs {
        fa.fill(0);
        fb.fill(0);
        for (i, &b) in s.iter().rev().enumerate() {
            if (mask & (1u8 << base_idx(b))) != 0 {
                fa[i] = 1;
            }
        }
        for (i, &b) in t.iter().enumerate() {
            if (mask & (1u8 << base_idx(b))) != 0 {
                fb[i] = 1;
            }
        }
        ntt(&mut fa, &roots);
        ntt(&mut fb, &roots);
        for i in 0..m {
            acc[i] += fa[i] as u64 * fb[i] as u64;
        }
    }

    let mut conv: Vec<u32> = acc.into_iter().map(|x| (x % MOD) as u32).collect();
    ntt(&mut conv, &roots);
    conv[1..].reverse();
    let n_inv = mod_pow(m as u64, MOD - 2);
    for x in &mut conv {
        *x = ((*x as u64 * n_inv) % MOD) as u32;
    }

    let mut best_raw = conv[n - 1];
    let mut best_d = 0usize;
    for d in 1..n {
        let raw = conv[n - 1 + d] + conv[d - 1];
        if raw > best_raw {
            best_raw = raw;
            best_d = d;
        }
    }

    println!("{} {}", mult * best_raw as i64 + offset, best_d);
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let s = it.next().unwrap().as_bytes();
    let t = it.next().unwrap().as_bytes();

    if s == t {
        println!("{} 0", n);
        return;
    }

    if n <= 3500 {
        solve_bitpack(n, s, t);
    } else {
        solve_fnt(n, s, t);
    }
}
