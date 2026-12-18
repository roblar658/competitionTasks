use std::io::{self, Read};
use std::thread;

const M1: u32 = 998_244_353; // 119 * 2^23 + 1
const M2: u32 = 469_762_049; // 7   * 2^26 + 1
const M3: u32 = 167_772_161; // 5   * 2^25 + 1
const ROOT: u32 = 3;

const M1_INV: u32 = neg_mod_inv_u32(M1);
const M2_INV: u32 = neg_mod_inv_u32(M2);
const M3_INV: u32 = neg_mod_inv_u32(M3);

const fn neg_mod_inv_u32(m: u32) -> u32 {
    let mut inv = 1u32;
    let mut i = 0;
    while i < 5 {
        inv = inv.wrapping_mul(2u32.wrapping_sub(m.wrapping_mul(inv)));
        i += 1;
    }
    inv.wrapping_neg()
}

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

#[inline(always)]
fn mod2<const M: u32>(x: u32) -> u32 {
    let two_m = M * 2;
    if x >= two_m { x - two_m } else { x }
}

/// Montgomery-multiplikasjon: (a * b * 2^-32) mod M i [0, 2M).
/// Krever a * b < M * 2^32 (f.eks. a < 4M og b < M, eller begge < 2M).
#[inline(always)]
fn mont_mul<const M: u32, const M_INV: u32>(a: u32, b: u32) -> u32 {
    let t = a as u64 * b as u64;
    let u = (t as u32).wrapping_mul(M_INV);
    ((t + u as u64 * M as u64) >> 32) as u32
}

/// Samme som `mont_mul`, men redusert helt ned til [0, M).
#[inline(always)]
fn mont_mul_m<const M: u32, const M_INV: u32>(a: u32, b: u32) -> u32 {
    let y = mont_mul::<M, M_INV>(a, b);
    if y >= M { y - M } else { y }
}

#[inline(always)]
fn sum4_mod<const M: u32>(a: u32, b: u32, c: u32, d: u32) -> u32 {
    let mut s = a + b;
    if s >= M {
        s -= M;
    }
    let mut t = c + d;
    if t >= M {
        t -= M;
    }
    s += t;
    if s >= M {
        s -= M;
    }
    s
}

#[inline(always)]
fn sum2_mod<const M: u32>(a: u32, b: u32) -> u32 {
    let s = a + b;
    if s >= M { s - M } else { s }
}

struct Roots {
    one_mont: u32,
    imag: u32,
    iimag: u32,
    rate2: [u32; 30],
    irate2: [u32; 30],
    rate3: [u32; 30],
    irate3: [u32; 30],
}

impl Roots {
    fn new<const M: u32, const M_INV: u32, const G: u32>() -> Self {
        let m64 = M as u64;
        let to_mont = |x: u32| -> u32 { (((x as u64) << 32) % m64) as u32 };
        let rank = (M - 1).trailing_zeros() as usize;

        let mut es = [0u32; 30];
        let mut ies = [0u32; 30];
        for i in 0..=rank - 2 {
            let e = mod_pow(G as u64, ((M - 1) >> (i + 2)) as u64, m64) as u32;
            let ie = mod_pow(e as u64, (M - 2) as u64, m64) as u32;
            es[i] = to_mont(e);
            ies[i] = to_mont(ie);
        }

        let one_mont = to_mont(1);
        let mut rate2 = [0u32; 30];
        let mut irate2 = [0u32; 30];
        let mut now = one_mont;
        let mut inow = one_mont;
        for i in 0..=rank - 2 {
            rate2[i] = mont_mul_m::<M, M_INV>(es[i], now);
            irate2[i] = mont_mul_m::<M, M_INV>(ies[i], inow);
            now = mont_mul_m::<M, M_INV>(now, ies[i]);
            inow = mont_mul_m::<M, M_INV>(inow, es[i]);
        }

        let mut rate3 = [0u32; 30];
        let mut irate3 = [0u32; 30];
        let mut now = one_mont;
        let mut inow = one_mont;
        for i in 0..=rank - 3 {
            rate3[i] = mont_mul_m::<M, M_INV>(es[i + 1], now);
            irate3[i] = mont_mul_m::<M, M_INV>(ies[i + 1], inow);
            now = mont_mul_m::<M, M_INV>(now, ies[i + 1]);
            inow = mont_mul_m::<M, M_INV>(inow, es[i + 1]);
        }

        Self {
            one_mont,
            imag: es[0],
            iimag: ies[0],
            rate2,
            irate2,
            rate3,
            irate3,
        }
    }
}

/// Forlengs DIF radix-4 NTT (normal -> bit-reversert orden). Ingen bit-reversering trengs.
fn ntt_forward<const M: u32, const M_INV: u32>(a: &mut [u32], roots: &Roots) {
    let k = a.len().trailing_zeros() as usize;
    let two_m = M * 2;
    let imag = roots.imag;
    let mut len = k;

    while len >= 2 {
        let p = 1usize << (len - 2);
        let blocks = 1usize << (k - len);
        let mut rot = roots.one_mont;

        for (s, chunk) in a.chunks_exact_mut(p << 2).enumerate() {
            let (c01, c23) = chunk.split_at_mut(p << 1);
            let (c0, c1) = c01.split_at_mut(p);
            let (c2, c3) = c23.split_at_mut(p);

            if s == 0 {
                for (((a0, a1), a2), a3) in c0
                    .iter_mut()
                    .zip(c1.iter_mut())
                    .zip(c2.iter_mut())
                    .zip(c3.iter_mut())
                {
                    let x0 = *a0;
                    let x1 = *a1;
                    let x2 = *a2;
                    let x3 = *a3;
                    let t0 = mod2::<M>(x0 + x2);
                    let t1 = mod2::<M>(x1 + x3);
                    let t2 = mod2::<M>(x0 + two_m - x2);
                    let t3 = mont_mul::<M, M_INV>(x1 + two_m - x3, imag);
                    *a0 = mod2::<M>(t0 + t1);
                    *a1 = mod2::<M>(t0 + two_m - t1);
                    *a2 = mod2::<M>(t2 + t3);
                    *a3 = mod2::<M>(t2 + two_m - t3);
                }
            } else {
                let rot2 = mont_mul_m::<M, M_INV>(rot, rot);
                let rot3 = mont_mul_m::<M, M_INV>(rot2, rot);
                for (((a0, a1), a2), a3) in c0
                    .iter_mut()
                    .zip(c1.iter_mut())
                    .zip(c2.iter_mut())
                    .zip(c3.iter_mut())
                {
                    let x0 = *a0;
                    let x1 = mont_mul::<M, M_INV>(*a1, rot);
                    let x2 = mont_mul::<M, M_INV>(*a2, rot2);
                    let x3 = mont_mul::<M, M_INV>(*a3, rot3);
                    let t0 = mod2::<M>(x0 + x2);
                    let t1 = mod2::<M>(x1 + x3);
                    let t2 = mod2::<M>(x0 + two_m - x2);
                    let t3 = mont_mul::<M, M_INV>(x1 + two_m - x3, imag);
                    *a0 = mod2::<M>(t0 + t1);
                    *a1 = mod2::<M>(t0 + two_m - t1);
                    *a2 = mod2::<M>(t2 + t3);
                    *a3 = mod2::<M>(t2 + two_m - t3);
                }
            }

            if s + 1 < blocks {
                rot = mont_mul_m::<M, M_INV>(rot, roots.rate3[(!s).trailing_zeros() as usize]);
            }
        }
        len -= 2;
    }

    if len == 1 {
        let blocks = a.len() >> 1;
        let mut rot = roots.one_mont;
        for (s, pair) in a.chunks_exact_mut(2).enumerate() {
            let x0 = pair[0];
            let x1 = if s == 0 {
                pair[1]
            } else {
                mont_mul::<M, M_INV>(pair[1], rot)
            };
            pair[0] = mod2::<M>(x0 + x1);
            pair[1] = mod2::<M>(x0 + two_m - x1);
            if s + 1 < blocks {
                rot = mont_mul_m::<M, M_INV>(rot, roots.rate2[(!s).trailing_zeros() as usize]);
            }
        }
    }
}

/// Invers DIT radix-4 NTT (bit-reversert -> normal orden).
/// Kompenserer samtidig for 2^-32-faktoren fra `pointwise_mul`.
fn ntt_inverse<const M: u32, const M_INV: u32>(a: &mut [u32], roots: &Roots) {
    let n = a.len();
    let k = n.trailing_zeros() as usize;
    let two_m = M * 2;
    let iimag = roots.iimag;
    let mut len = 0usize;

    if k & 1 == 1 {
        let blocks = n >> 1;
        let mut irot = roots.one_mont;
        for (s, pair) in a.chunks_exact_mut(2).enumerate() {
            let x0 = pair[0];
            let x1 = pair[1];
            pair[0] = mod2::<M>(x0 + x1);
            pair[1] = if s == 0 {
                mod2::<M>(x0 + two_m - x1)
            } else {
                mont_mul::<M, M_INV>(x0 + two_m - x1, irot)
            };
            if s + 1 < blocks {
                irot = mont_mul_m::<M, M_INV>(irot, roots.irate2[(!s).trailing_zeros() as usize]);
            }
        }
        len = 1;
    }

    while len + 2 <= k {
        len += 2;
        let p = 1usize << (len - 2);
        let blocks = 1usize << (k - len);
        let mut irot = roots.one_mont;

        for (s, chunk) in a.chunks_exact_mut(p << 2).enumerate() {
            let (c01, c23) = chunk.split_at_mut(p << 1);
            let (c0, c1) = c01.split_at_mut(p);
            let (c2, c3) = c23.split_at_mut(p);

            if s == 0 {
                for (((a0, a1), a2), a3) in c0
                    .iter_mut()
                    .zip(c1.iter_mut())
                    .zip(c2.iter_mut())
                    .zip(c3.iter_mut())
                {
                    let x0 = *a0;
                    let x1 = *a1;
                    let x2 = *a2;
                    let x3 = *a3;
                    let t0 = mod2::<M>(x0 + x1);
                    let t1 = mod2::<M>(x2 + x3);
                    let t2 = mod2::<M>(x0 + two_m - x1);
                    let t3 = mont_mul::<M, M_INV>(x2 + two_m - x3, iimag);
                    *a0 = mod2::<M>(t0 + t1);
                    *a1 = mod2::<M>(t2 + t3);
                    *a2 = mod2::<M>(t0 + two_m - t1);
                    *a3 = mod2::<M>(t2 + two_m - t3);
                }
            } else {
                let irot2 = mont_mul_m::<M, M_INV>(irot, irot);
                let irot3 = mont_mul_m::<M, M_INV>(irot2, irot);
                for (((a0, a1), a2), a3) in c0
                    .iter_mut()
                    .zip(c1.iter_mut())
                    .zip(c2.iter_mut())
                    .zip(c3.iter_mut())
                {
                    let x0 = *a0;
                    let x1 = *a1;
                    let x2 = *a2;
                    let x3 = *a3;
                    let t0 = mod2::<M>(x0 + x1);
                    let t1 = mod2::<M>(x2 + x3);
                    let t2 = mod2::<M>(x0 + two_m - x1);
                    let t3 = mont_mul::<M, M_INV>(x2 + two_m - x3, iimag);
                    *a0 = mod2::<M>(t0 + t1);
                    *a1 = mont_mul::<M, M_INV>(t2 + t3, irot);
                    *a2 = mont_mul::<M, M_INV>(t0 + two_m - t1, irot2);
                    *a3 = mont_mul::<M, M_INV>(t2 + two_m - t3, irot3);
                }
            }

            if s + 1 < blocks {
                irot = mont_mul_m::<M, M_INV>(irot, roots.irate3[(!s).trailing_zeros() as usize]);
            }
        }
    }

    // inv_n * R^2 mod M kansellerer både `n` og `R^-1` fra punktvis Montgomery-produkt.
    let inv_n = mod_pow(n as u64, (M - 2) as u64, M as u64);
    let r2 = ((1u128 << 64) % M as u128) as u64;
    let scale_mont = ((inv_n * r2) % M as u64) as u32;
    for x in a.iter_mut() {
        *x = mont_mul_m::<M, M_INV>(*x, scale_mont);
    }
}

#[derive(Clone, Copy)]
struct Plan {
    transposed: bool,
    cyclic: bool,
    rr: usize,
    cc: usize,
    ss: usize,
    n_fft: usize,
}

fn choose_plan(r: usize, c: usize) -> Plan {
    let make = |transposed: bool, rr: usize, cc: usize| -> Plan {
        let s_lin = 2 * cc - 1;
        let vec_len = (rr - 1) * s_lin + cc;
        let lin_len = 2 * vec_len - 1;
        let n_lin = lin_len.next_power_of_two();
        if rr.is_power_of_two() {
            let s_cyc = s_lin.next_power_of_two();
            let n_cyc = rr * s_cyc;
            if n_cyc < n_lin {
                return Plan {
                    transposed,
                    cyclic: true,
                    rr,
                    cc,
                    ss: s_cyc,
                    n_fft: n_cyc,
                };
            }
        }
        Plan {
            transposed,
            cyclic: false,
            rr,
            cc,
            ss: s_lin,
            n_fft: n_lin,
        }
    };

    let normal = make(false, r, c);
    let trans = make(true, c, r);
    if trans.n_fft < normal.n_fft {
        trans
    } else {
        normal
    }
}

fn convolve_mod<const M: u32, const M_INV: u32>(
    a_raw: &[i64],
    b_raw: &[i64],
    r: usize,
    c: usize,
    min_a: i64,
    min_b: i64,
    fast_a: bool,
    fast_b: bool,
    plan: Plan,
    par_inner: bool,
) -> Vec<u32> {
    let mut fa = vec![0u32; plan.n_fft];
    let mut fb = vec![0u32; plan.n_fft];
    let m64 = M as u64;
    let min_a_u = min_a as u64;
    let min_b_u = min_b as u64;
    let ss = plan.ss;

    if !plan.transposed {
        for row in 0..r {
            let src = row * c;
            let a_row = &a_raw[src..src + c];
            let b_row = &b_raw[src..src + c];
            let a_dst = (r - 1 - row) * ss;
            let b_dst = row * ss;
            let fa_row = &mut fa[a_dst..a_dst + c];
            let fb_row = &mut fb[b_dst..b_dst + c];

            if fast_a {
                for (d, &x) in fa_row.iter_mut().rev().zip(a_row) {
                    *d = (x as u64).wrapping_sub(min_a_u) as u32;
                }
            } else {
                for (d, &x) in fa_row.iter_mut().rev().zip(a_row) {
                    *d = ((x as u64).wrapping_sub(min_a_u) % m64) as u32;
                }
            }

            if fast_b {
                for (d, &x) in fb_row.iter_mut().zip(b_row) {
                    *d = (x as u64).wrapping_sub(min_b_u) as u32;
                }
            } else {
                for (d, &x) in fb_row.iter_mut().zip(b_row) {
                    *d = ((x as u64).wrapping_sub(min_b_u) % m64) as u32;
                }
            }
        }
    } else {
        for row in 0..r {
            let src = row * c;
            let a_off = r - 1 - row;
            for col in 0..c {
                let da = (c - 1 - col) * ss + a_off;
                let db = col * ss + row;
                let xa = (a_raw[src + col] as u64).wrapping_sub(min_a_u);
                let xb = (b_raw[src + col] as u64).wrapping_sub(min_b_u);
                fa[da] = if fast_a { xa as u32 } else { (xa % m64) as u32 };
                fb[db] = if fast_b { xb as u32 } else { (xb % m64) as u32 };
            }
        }
    }

    let roots = Roots::new::<M, M_INV, ROOT>();
    if par_inner {
        thread::scope(|s| {
            let h = s.spawn(|| ntt_forward::<M, M_INV>(&mut fb, &roots));
            ntt_forward::<M, M_INV>(&mut fa, &roots);
            h.join().unwrap();
        });
    } else {
        ntt_forward::<M, M_INV>(&mut fa, &roots);
        ntt_forward::<M, M_INV>(&mut fb, &roots);
    }

    for (x, &y) in fa.iter_mut().zip(fb.iter()) {
        *x = mont_mul::<M, M_INV>(*x, y);
    }
    drop(fb);

    ntt_inverse::<M, M_INV>(&mut fa, &roots);
    fa
}

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn next_i64(&mut self) -> Option<i64> {
        let b = self.buf;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        if p >= len {
            self.pos = p;
            return None;
        }
        let neg = b[p] == b'-';
        if neg || b[p] == b'+' {
            p += 1;
        }
        let mut val = 0u64;
        while p < len {
            let d = b[p].wrapping_sub(b'0');
            if d > 9 {
                break;
            }
            val = val * 10 + d as u64;
            p += 1;
        }
        self.pos = p;
        Some(if neg {
            val.wrapping_neg() as i64
        } else {
            val as i64
        })
    }
}

#[inline(always)]
fn eval_cell<const M: u32>(
    c: &[u32],
    u_t: usize,
    k_t: usize,
    rr: usize,
    cc: usize,
    ss: usize,
    shift_r: usize,
    cyclic: bool,
) -> u32 {
    let base = u_t * ss + k_t;
    let has_c = k_t + 1 < cc;
    let has_r = !cyclic && u_t + 1 < rr;
    match (has_r, has_c) {
        (true, true) => sum4_mod::<M>(
            c[base],
            c[base + cc],
            c[base + shift_r],
            c[base + cc + shift_r],
        ),
        (true, false) => sum2_mod::<M>(c[base], c[base + shift_r]),
        (false, true) => sum2_mod::<M>(c[base], c[base + cc]),
        (false, false) => c[base],
    }
}

fn solve() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner {
        buf: &input,
        pos: 0,
    };

    let r = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };
    let c = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };
    if r == 0 || c == 0 {
        return;
    }

    let n = r * c;
    let mut a = Vec::with_capacity(n);
    let mut min_a = i64::MAX;
    let mut max_a = i64::MIN;
    let mut sum_a = 0i128;
    for _ in 0..n {
        let x = sc.next_i64().unwrap();
        min_a = min_a.min(x);
        max_a = max_a.max(x);
        sum_a += x as i128;
        a.push(x);
    }

    let mut b = Vec::with_capacity(n);
    let mut min_b = i64::MAX;
    let mut max_b = i64::MIN;
    let mut sum_b = 0i128;
    for _ in 0..n {
        let x = sc.next_i64().unwrap();
        min_b = min_b.min(x);
        max_b = max_b.max(x);
        sum_b += x as i128;
        b.push(x);
    }

    let span_a = (max_a as i128 - min_a as i128) as u128;
    let span_b = (max_b as i128 - min_b as i128) as u128;
    let m_a = -(min_a as i128);
    let m_b = -(min_b as i128);
    let sum_a_shifted = (sum_a + m_a * n as i128) as u128;
    let sum_b_shifted = (sum_b + m_b * n as i128) as u128;
    let max_coeff = sum_a_shifted
        .saturating_mul(span_b)
        .min(span_a.saturating_mul(sum_b_shifted));

    if max_coeff == 0 {
        let ans = if span_a == 0 {
            a[0] as i128 * sum_b
        } else {
            b[0] as i128 * sum_a
        };
        println!("{} {} {}", 1 % r, 0, ans);
        return;
    }

    let plan = choose_plan(r, c);
    assert!(
        plan.n_fft <= (1 << 23),
        "R*C er for stor for 3-primtalls NTT (krever n_fft <= 2^23)"
    );

    let m1_u128 = M1 as u128;
    let m12_u128 = m1_u128 * M2 as u128;
    let m123_u128 = m12_u128 * M3 as u128;
    assert!(
        max_coeff < m123_u128,
        "max_coeff overstiger 3-primtalls NTT-grensen (~7.87e25)"
    );

    let need2 = max_coeff >= m1_u128;
    let need3 = max_coeff >= m12_u128;
    let threads = thread::available_parallelism().map_or(1, |t| t.get());
    let use_par = plan.n_fft >= (1 << 16) && threads >= 2;

    let (c1, c2, c3) = if !need2 {
        let c1 = convolve_mod::<M1, M1_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M1 as u128,
            span_b < M1 as u128,
            plan,
            use_par,
        );
        (c1, None, None)
    } else if !need3 {
        if use_par {
            let inner = threads >= 4;
            let (c1, c2) = thread::scope(|s| {
                let h2 = s.spawn(|| {
                    convolve_mod::<M2, M2_INV>(
                        &a,
                        &b,
                        r,
                        c,
                        min_a,
                        min_b,
                        span_a < M2 as u128,
                        span_b < M2 as u128,
                        plan,
                        inner,
                    )
                });
                let c1 = convolve_mod::<M1, M1_INV>(
                    &a,
                    &b,
                    r,
                    c,
                    min_a,
                    min_b,
                    span_a < M1 as u128,
                    span_b < M1 as u128,
                    plan,
                    inner,
                );
                (c1, h2.join().unwrap())
            });
            (c1, Some(c2), None)
        } else {
            let c1 = convolve_mod::<M1, M1_INV>(
                &a,
                &b,
                r,
                c,
                min_a,
                min_b,
                span_a < M1 as u128,
                span_b < M1 as u128,
                plan,
                false,
            );
            let c2 = convolve_mod::<M2, M2_INV>(
                &a,
                &b,
                r,
                c,
                min_a,
                min_b,
                span_a < M2 as u128,
                span_b < M2 as u128,
                plan,
                false,
            );
            (c1, Some(c2), None)
        }
    } else if use_par {
        let inner = threads >= 6;
        let (c1, c2, c3) = thread::scope(|s| {
            let h2 = s.spawn(|| {
                convolve_mod::<M2, M2_INV>(
                    &a,
                    &b,
                    r,
                    c,
                    min_a,
                    min_b,
                    span_a < M2 as u128,
                    span_b < M2 as u128,
                    plan,
                    inner,
                )
            });
            let h3 = s.spawn(|| {
                convolve_mod::<M3, M3_INV>(
                    &a,
                    &b,
                    r,
                    c,
                    min_a,
                    min_b,
                    span_a < M3 as u128,
                    span_b < M3 as u128,
                    plan,
                    inner,
                )
            });
            let c1 = convolve_mod::<M1, M1_INV>(
                &a,
                &b,
                r,
                c,
                min_a,
                min_b,
                span_a < M1 as u128,
                span_b < M1 as u128,
                plan,
                inner,
            );
            (c1, h2.join().unwrap(), h3.join().unwrap())
        });
        (c1, Some(c2), Some(c3))
    } else {
        let c1 = convolve_mod::<M1, M1_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M1 as u128,
            span_b < M1 as u128,
            plan,
            false,
        );
        let c2 = convolve_mod::<M2, M2_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M2 as u128,
            span_b < M2 as u128,
            plan,
            false,
        );
        let c3 = convolve_mod::<M3, M3_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M3 as u128,
            span_b < M3 as u128,
            plan,
            false,
        );
        (c1, Some(c2), Some(c3))
    };

    drop(a);
    drop(b);

    let inv_m1_m2 = mod_pow((M1 % M2) as u64, (M2 - 2) as u64, M2 as u64);
    let inv_m1_m2_mont = ((inv_m1_m2 << 32) % M2 as u64) as u32;
    let m12_u64 = M1 as u64 * M2 as u64;
    let inv_m12_m3 = mod_pow(m12_u64 % M3 as u64, (M3 - 2) as u64, M3 as u64);
    let inv_m12_m3_mont = ((inv_m12_m3 << 32) % M3 as u64) as u32;

    let rr = plan.rr;
    let cc = plan.cc;
    let ss = plan.ss;
    let shift_r = rr * ss;
    let cyclic = plan.cyclic;
    let transposed = plan.transposed;

    let mut best_val = 0u128;
    let mut best_u = 0usize;
    let mut best_j = 0usize;
    let mut initialized = false;

    let mut update = |val: u128, u_t: usize, k_t: usize| {
        let (u, j) = if !transposed {
            (u_t, cc - 1 - k_t)
        } else {
            let j = if u_t == rr - 1 { 0 } else { rr - 1 - u_t };
            (k_t, j)
        };
        if !initialized
            || val > best_val
            || (val == best_val && (u < best_u || (u == best_u && j < best_j)))
        {
            best_val = val;
            best_u = u;
            best_j = j;
            initialized = true;
        }
    };

    match (c2.as_deref(), c3.as_deref()) {
        (None, _) => {
            for u_t in 0..rr {
                for k_t in 0..cc {
                    let r1 = eval_cell::<M1>(&c1, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    update(r1 as u128, u_t, k_t);
                }
            }
        }
        (Some(c2), None) => {
            for u_t in 0..rr {
                for k_t in 0..cc {
                    let r1 = eval_cell::<M1>(&c1, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    let r2 = eval_cell::<M2>(c2, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    let mut r1m2 = r1;
                    if r1m2 >= M2 * 2 {
                        r1m2 -= M2 * 2;
                    }
                    if r1m2 >= M2 {
                        r1m2 -= M2;
                    }
                    let diff1 = if r2 >= r1m2 { r2 - r1m2 } else { r2 + M2 - r1m2 };
                    let t1 = mont_mul_m::<M2, M2_INV>(diff1, inv_m1_m2_mont);
                    let val = r1 as u64 + M1 as u64 * t1 as u64;
                    update(val as u128, u_t, k_t);
                }
            }
        }
        (Some(c2), Some(c3)) => {
            for u_t in 0..rr {
                for k_t in 0..cc {
                    let r1 = eval_cell::<M1>(&c1, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    let r2 = eval_cell::<M2>(c2, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    let r3 = eval_cell::<M3>(c3, u_t, k_t, rr, cc, ss, shift_r, cyclic);
                    let mut r1m2 = r1;
                    if r1m2 >= M2 * 2 {
                        r1m2 -= M2 * 2;
                    }
                    if r1m2 >= M2 {
                        r1m2 -= M2;
                    }
                    let diff1 = if r2 >= r1m2 { r2 - r1m2 } else { r2 + M2 - r1m2 };
                    let t1 = mont_mul_m::<M2, M2_INV>(diff1, inv_m1_m2_mont);
                    let x12 = r1 as u64 + M1 as u64 * t1 as u64;
                    let x12m3 = (x12 % M3 as u64) as u32;
                    let diff2 = if r3 >= x12m3 { r3 - x12m3 } else { r3 + M3 - x12m3 };
                    let t2 = mont_mul_m::<M3, M3_INV>(diff2, inv_m12_m3_mont);
                    let val = x12 as u128 + m12_u128 * t2 as u128;
                    update(val, u_t, k_t);
                }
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
