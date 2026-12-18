use std::io::{self, Read};

const M1: u32 = 998_244_353; // 119 * 2^23 + 1
const M2: u32 = 469_762_049; // 7   * 2^26 + 1
const M3: u32 = 167_772_161; // 5   * 2^25 + 1
const ROOT: u32 = 3;

fn mod_pow(mut base: u64, mut exp: u64, m: u64) -> u64 {
    let mut res = 1u64;
    base %= m;
    while exp > 0 {
        if exp & 1 == 1 {
            res = res * base % m;
        }
        base = base * base % m;
        exp >>= 1;
    }
    res
}

fn ntt(a: &mut [u32], invert: bool, m: u32, root: u32) {
    let n = a.len();
    debug_assert!(n.is_power_of_two());

    // Bit-reversering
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

    let m64 = m as u64;
    let base_root = if invert {
        mod_pow(root as u64, m64 - 2, m64)
    } else {
        root as u64
    };

    let mut len = 2usize;
    let mut roots = Vec::with_capacity(n / 2);
    while len <= n {
        let half = len >> 1;
        let wlen = mod_pow(base_root, (m64 - 1) / len as u64, m64);
        roots.clear();
        let mut w = 1u64;
        for _ in 0..half {
            roots.push(w);
            w = w * wlen % m64;
        }

        for i in (0..n).step_by(len) {
            let (left, right) = a[i..i + len].split_at_mut(half);
            for (u_ref, (v_ref, &w)) in
                left.iter_mut().zip(right.iter_mut().zip(roots.iter()))
            {
                let u = *u_ref;
                let v = ((*v_ref as u64 * w) % m64) as u32;
                let add = u + v;
                *u_ref = if add >= m { add - m } else { add };
                *v_ref = if u >= v { u - v } else { u + m - v };
            }
        }
        len <<= 1;
    }

    if invert {
        let inv_n = mod_pow(n as u64, m64 - 2, m64);
        for x in a.iter_mut() {
            *x = ((*x as u64 * inv_n) % m64) as u32;
        }
    }
}

fn convolve_mod(
    a_raw: &[i64],
    b_raw: &[i64],
    r: usize,
    c: usize,
    m_a: i128,
    m_b: i128,
    m: u32,
    root: u32,
    n_fft: usize,
) -> Vec<u32> {
    let s = 2 * c;
    let m128 = m as u128;
    let mut fa = vec![0u32; n_fft];
    let mut fb = vec![0u32; n_fft];

    // Samme eksponentplassering som strengpakkingen i Python:
    // A[row][col] -> (R - 1 - row) * S + (C - 1 - col)
    // B[row][col] -> row * S + col
    for row in 0..r {
        let a_dst = (r - 1 - row) * s;
        let b_dst = row * s;
        let src = row * c;
        for col in 0..c {
            let va = ((a_raw[src + col] as i128 + m_a) as u128 % m128) as u32;
            let vb = ((b_raw[src + col] as i128 + m_b) as u128 % m128) as u32;
            fa[a_dst + (c - 1 - col)] = va;
            fb[b_dst + col] = vb;
        }
    }

    ntt(&mut fa, false, m, root);
    ntt(&mut fb, false, m, root);

    let m64 = m as u64;
    for (x, y) in fa.iter_mut().zip(fb.iter()) {
        *x = ((*x as u64 * *y as u64) % m64) as u32;
    }
    drop(fb);

    ntt(&mut fa, true, m, root);
    fa
}

fn solve() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let r: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let c: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    if r == 0 || c == 0 {
        return;
    }

    let n = r * c;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(it.next().unwrap().parse::<i64>().unwrap());
    }
    let mut b = Vec::with_capacity(n);
    for _ in 0..n {
        b.push(it.next().unwrap().parse::<i64>().unwrap());
    }

    let (mut min_a, mut max_a) = (a[0], a[0]);
    let mut sum_a: i128 = 0;
    for &x in &a {
        min_a = min_a.min(x);
        max_a = max_a.max(x);
        sum_a += x as i128;
    }

    let (mut min_b, mut max_b) = (b[0], b[0]);
    let mut sum_b: i128 = 0;
    for &x in &b {
        min_b = min_b.min(x);
        max_b = max_b.max(x);
        sum_b += x as i128;
    }

    let m_a = -(min_a as i128);
    let m_b = -(min_b as i128);
    let span_a = (max_a as i128 - min_a as i128) as u128;
    let span_b = (max_b as i128 - min_b as i128) as u128;
    let sum_a_shifted = (sum_a + m_a * n as i128) as u128;
    let sum_b_shifted = (sum_b + m_b * n as i128) as u128;
    let max_coeff = sum_a_shifted
        .saturating_mul(span_b)
        .min(span_a.saturating_mul(sum_b_shifted));

    if max_coeff == 0 {
        let ans = if span_a == 0 {
            (a[0] as i128) * sum_b
        } else {
            (b[0] as i128) * sum_a
        };
        println!("{} {} {}", 1 % r, 0, ans);
        return;
    }

    let s = 2 * c;
    let vec_len = (r - 1) * s + c; // = R * S - C
    let lin_len = 2 * vec_len - 1;
    let n_fft = lin_len.next_power_of_two();
    assert!(
        n_fft <= (1 << 23),
        "R*C er for stor for 3-primtalls NTT (krever n_fft <= 2^23)"
    );

    let m1_u128 = M1 as u128;
    let m12_u128 = (M1 as u128) * (M2 as u128);
    let m123_u128 = m12_u128 * (M3 as u128);
    assert!(
        max_coeff < m123_u128,
        "max_coeff overstiger 3-primtalls NTT-grensen (~7.87e25)"
    );

    // Bruk kun så mange NTT-primtall som max_coeff faktisk krever
    let c1 = convolve_mod(&a, &b, r, c, m_a, m_b, M1, ROOT, n_fft);
    let c2 = if max_coeff >= m1_u128 {
        Some(convolve_mod(&a, &b, r, c, m_a, m_b, M2, ROOT, n_fft))
    } else {
        None
    };
    let c3 = if max_coeff >= m12_u128 {
        Some(convolve_mod(&a, &b, r, c, m_a, m_b, M3, ROOT, n_fft))
    } else {
        None
    };

    let inv_m1_m2 = mod_pow((M1 % M2) as u64, (M2 - 2) as u64, M2 as u64) as u32;
    let m12_u64 = (M1 as u64) * (M2 as u64);
    let inv_m12_m3 = mod_pow(m12_u64 % M3 as u64, (M3 - 2) as u64, M3 as u64) as u32;

    let get = |idx: usize| -> u128 {
        if idx >= lin_len {
            return 0;
        }
        let r1 = c1[idx];
        match (&c2, &c3) {
            (None, _) => r1 as u128,
            (Some(c2), None) => {
                let r2 = c2[idx];
                let r1m2 = r1 % M2;
                let diff = if r2 >= r1m2 { r2 - r1m2 } else { r2 + M2 - r1m2 };
                let t1 = ((diff as u64 * inv_m1_m2 as u64) % M2 as u64) as u64;
                (r1 as u64 + M1 as u64 * t1) as u128
            }
            (Some(c2), Some(c3)) => {
                let r2 = c2[idx];
                let r1m2 = r1 % M2;
                let diff1 = if r2 >= r1m2 { r2 - r1m2 } else { r2 + M2 - r1m2 };
                let t1 = ((diff1 as u64 * inv_m1_m2 as u64) % M2 as u64) as u64;
                let x12 = r1 as u64 + M1 as u64 * t1;

                let r3 = c3[idx];
                let x12m3 = (x12 % M3 as u64) as u32;
                let diff2 = if r3 >= x12m3 { r3 - x12m3 } else { r3 + M3 - x12m3 };
                let t2 = ((diff2 as u64 * inv_m12_m3 as u64) % M3 as u64) as u128;
                x12 as u128 + m12_u128 * t2
            }
        }
    };

    // Fold rader (mod R) og kolonner (mod C), med identisk løkkerekkefølge for tie-breaking
    let shift_r = r * s;
    let mut best_val = 0u128;
    let mut initialized = false;
    let mut best_u = 0usize;
    let mut best_j = 0usize;

    for u in 0..r {
        let row_base = u * s;
        for j in 0..c {
            let k = c - 1 - j;
            let base = row_base + k;
            let val =
                get(base) + get(base + c) + get(base + shift_r) + get(base + c + shift_r);
            if !initialized || val > best_val {
                best_val = val;
                initialized = true;
                best_u = u;
                best_j = j;
            }
        }
    }

    let best_dr = (best_u + 1) % r;
    let best_dc = (c - best_j) % c;
    let offset = m_b * sum_a + m_a * (sum_b + m_b * n as i128);
    let ans = best_val as i128 - offset;
    println!("{best_dr} {best_dc} {ans}");
}

fn main() {
    solve();
}
