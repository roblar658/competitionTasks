use std::io::{self, Read};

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
#[inline(always)]
fn mont_mul<const M: u32, const M_INV: u32>(a: u32, b: u32) -> u32 {
    let t = a as u64 * b as u64;
    let u = (t as u32).wrapping_mul(M_INV);
    ((t + u as u64 * M as u64) >> 32) as u32
}

/// Samme som `mont_mul`, redusert ned til [0, M).
#[inline(always)]
fn mont_mul_m<const M: u32, const M_INV: u32>(a: u32, b: u32) -> u32 {
    let y = mont_mul::<M, M_INV>(a, b);
    if y >= M { y - M } else { y }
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

/// Forlengs DIF radix-4 NTT over `n_len` vektorer av bredde `w` (W=1 for 1D-rad, W>1 for SIMD-kolonner).
fn ntt_forward_impl<const M: u32, const M_INV: u32, const W: usize>(
    a: &mut [u32],
    width: usize,
    roots: &Roots,
) {
    let w = if W == 0 { width } else { W };
    let n_len = a.len() / w;
    let k = n_len.trailing_zeros() as usize;
    let two_m = M * 2;
    let imag = roots.imag;
    let mut len = k;

    while len >= 2 {
        let pw = (1usize << (len - 2)) * w;
        let blocks = 1usize << (k - len);
        let mut rot = roots.one_mont;

        for (s, chunk) in a.chunks_exact_mut(pw << 2).enumerate() {
            let (c01, c23) = chunk.split_at_mut(pw << 1);
            let (c0, c1) = c01.split_at_mut(pw);
            let (c2, c3) = c23.split_at_mut(pw);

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
        let blocks = n_len >> 1;
        let mut rot = roots.one_mont;
        for (s, chunk) in a.chunks_exact_mut(w << 1).enumerate() {
            let (c0, c1) = chunk.split_at_mut(w);
            if s == 0 {
                for (a0, a1) in c0.iter_mut().zip(c1.iter_mut()) {
                    let x0 = *a0;
                    let x1 = *a1;
                    *a0 = mod2::<M>(x0 + x1);
                    *a1 = mod2::<M>(x0 + two_m - x1);
                }
            } else {
                for (a0, a1) in c0.iter_mut().zip(c1.iter_mut()) {
                    let x0 = *a0;
                    let x1 = mont_mul::<M, M_INV>(*a1, rot);
                    *a0 = mod2::<M>(x0 + x1);
                    *a1 = mod2::<M>(x0 + two_m - x1);
                }
            }
            if s + 1 < blocks {
                rot = mont_mul_m::<M, M_INV>(rot, roots.rate2[(!s).trailing_zeros() as usize]);
            }
        }
    }
}

/// Invers DIT radix-4 NTT uten slutt-skalering (skaleres samlet én gang til slutt).
fn ntt_inverse_raw_impl<const M: u32, const M_INV: u32, const W: usize>(
    a: &mut [u32],
    width: usize,
    roots: &Roots,
) {
    let w = if W == 0 { width } else { W };
    let n_len = a.len() / w;
    let k = n_len.trailing_zeros() as usize;
    let two_m = M * 2;
    let iimag = roots.iimag;
    let mut len = 0usize;

    if k & 1 == 1 {
        let blocks = n_len >> 1;
        let mut irot = roots.one_mont;
        for (s, chunk) in a.chunks_exact_mut(w << 1).enumerate() {
            let (c0, c1) = chunk.split_at_mut(w);
            if s == 0 {
                for (a0, a1) in c0.iter_mut().zip(c1.iter_mut()) {
                    let x0 = *a0;
                    let x1 = *a1;
                    *a0 = mod2::<M>(x0 + x1);
                    *a1 = mod2::<M>(x0 + two_m - x1);
                }
            } else {
                for (a0, a1) in c0.iter_mut().zip(c1.iter_mut()) {
                    let x0 = *a0;
                    let x1 = *a1;
                    *a0 = mod2::<M>(x0 + x1);
                    *a1 = mont_mul::<M, M_INV>(x0 + two_m - x1, irot);
                }
            }
            if s + 1 < blocks {
                irot = mont_mul_m::<M, M_INV>(irot, roots.irate2[(!s).trailing_zeros() as usize]);
            }
        }
        len = 1;
    }

    while len + 2 <= k {
        len += 2;
        let pw = (1usize << (len - 2)) * w;
        let blocks = 1usize << (k - len);
        let mut irot = roots.one_mont;

        for (s, chunk) in a.chunks_exact_mut(pw << 2).enumerate() {
            let (c01, c23) = chunk.split_at_mut(pw << 1);
            let (c0, c1) = c01.split_at_mut(pw);
            let (c2, c3) = c23.split_at_mut(pw);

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
}

#[inline]
fn ntt_forward_batched<const M: u32, const M_INV: u32>(
    a: &mut [u32],
    width: usize,
    roots: &Roots,
) {
    match width {
        64 => ntt_forward_impl::<M, M_INV, 64>(a, 64, roots),
        32 => ntt_forward_impl::<M, M_INV, 32>(a, 32, roots),
        16 => ntt_forward_impl::<M, M_INV, 16>(a, 16, roots),
        1 => ntt_forward_impl::<M, M_INV, 1>(a, 1, roots),
        _ => ntt_forward_impl::<M, M_INV, 0>(a, width, roots),
    }
}

#[inline]
fn ntt_inverse_raw_batched<const M: u32, const M_INV: u32>(
    a: &mut [u32],
    width: usize,
    roots: &Roots,
) {
    match width {
        64 => ntt_inverse_raw_impl::<M, M_INV, 64>(a, 64, roots),
        32 => ntt_inverse_raw_impl::<M, M_INV, 32>(a, 32, roots),
        16 => ntt_inverse_raw_impl::<M, M_INV, 16>(a, 16, roots),
        1 => ntt_inverse_raw_impl::<M, M_INV, 1>(a, 1, roots),
        _ => ntt_inverse_raw_impl::<M, M_INV, 0>(a, width, roots),
    }
}

#[derive(Clone, Copy)]
struct Plan {
    transposed: bool,
    cyclic_r: bool,
    cyclic_c: bool,
    rr: usize,
    cc: usize,
    nr: usize,
    nc: usize,
    cost: u128,
}

fn choose_plan(r: usize, c: usize) -> Plan {
    let make = |transposed: bool, rr: usize, cc: usize| -> Plan {
        let cyclic_r = rr.is_power_of_two();
        let cyclic_c = cc.is_power_of_two();
        let nr = if cyclic_r {
            rr
        } else {
            (2 * rr - 1).next_power_of_two()
        };
        let nc = if cyclic_c {
            cc
        } else {
            (2 * cc - 1).next_power_of_two()
        };
        let cost = (rr as u128) * (nc as u128) * (nc.trailing_zeros() as u128)
            + (nr as u128) * (nc as u128) * (nr.trailing_zeros() as u128);
        Plan {
            transposed,
            cyclic_r,
            cyclic_c,
            rr,
            cc,
            nr,
            nc,
            cost,
        }
    };

    let normal = make(false, r, c);
    let trans = make(true, c, r);
    if trans.cost < normal.cost || (trans.cost == normal.cost && trans.nr < normal.nr) {
        trans
    } else {
        normal
    }
}

/// Beregner ferdig foldet 2D syklisk krysskorrelasjon (størrelse rr * cc) modulo M.
fn convolve_2d_mod<const M: u32, const M_INV: u32>(
    a_raw: &[i64],
    b_raw: &[i64],
    r: usize,
    c: usize,
    min_a: i64,
    min_b: i64,
    fast_a: bool,
    fast_b: bool,
    plan: Plan,
) -> Vec<u32> {
    let rr = plan.rr;
    let cc = plan.cc;
    let nr = plan.nr;
    let nc = plan.nc;

    let mut fa = vec![0u32; rr * nc];
    let mut fb = vec![0u32; rr * nc];
    let m64 = M as u64;
    let min_a_u = min_a as u64;
    let min_b_u = min_b as u64;

    if !plan.transposed {
        for row in 0..r {
            let src = row * c;
            let a_row = &a_raw[src..src + c];
            let b_row = &b_raw[src..src + c];
            let a_dst = (r - 1 - row) * nc;
            let b_dst = row * nc;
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
                let da = (c - 1 - col) * nc + a_off;
                let db = col * nc + row;
                let xa = (a_raw[src + col] as u64).wrapping_sub(min_a_u);
                let xb = (b_raw[src + col] as u64).wrapping_sub(min_b_u);
                fa[da] = if fast_a { xa as u32 } else { (xa % m64) as u32 };
                fb[db] = if fast_b { xb as u32 } else { (xb % m64) as u32 };
            }
        }
    }

    let roots = Roots::new::<M, M_INV, ROOT>();

    // 1) Forlengs rad-NTT kun på de rr aktive radene (hver rad ligger i L1-cache)
    if nc > 1 {
        for row in fa.chunks_exact_mut(nc) {
            ntt_forward_impl::<M, M_INV, 1>(row, 1, &roots);
        }
        for row in fb.chunks_exact_mut(nc) {
            ntt_forward_impl::<M, M_INV, 1>(row, 1, &roots);
        }
    }

    // 2) Kolonne-NTT (forlengs, punktvis produkt, invers) + rad-folding i L2-cachevennlige striper
    if nr == 1 {
        for (x, &y) in fa.iter_mut().zip(fb.iter()) {
            *x = mont_mul::<M, M_INV>(*x, y);
        }
    } else {
        let strip = if nc <= 64 {
            nc
        } else {
            let target = (65_536 / nr).clamp(16, 64);
            1usize << (usize::BITS - 1 - target.leading_zeros())
        };
        let mut buf_a = vec![0u32; nr * strip];
        let mut buf_b = vec![0u32; nr * strip];

        for col0 in (0..nc).step_by(strip) {
            for row in 0..rr {
                let src_off = row * nc + col0;
                let dst_off = row * strip;
                buf_a[dst_off..dst_off + strip].copy_from_slice(&fa[src_off..src_off + strip]);
                buf_b[dst_off..dst_off + strip].copy_from_slice(&fb[src_off..src_off + strip]);
            }
            if nr > rr {
                buf_a[rr * strip..].fill(0);
                buf_b[rr * strip..].fill(0);
            }

            ntt_forward_batched::<M, M_INV>(&mut buf_a, strip, &roots);
            ntt_forward_batched::<M, M_INV>(&mut buf_b, strip, &roots);

            for (x, &y) in buf_a.iter_mut().zip(buf_b.iter()) {
                *x = mont_mul::<M, M_INV>(*x, y);
            }

            ntt_inverse_raw_batched::<M, M_INV>(&mut buf_a, strip, &roots);

            // Fold rader i frekvensdomenet før invers rad-NTT
            if plan.cyclic_r {
                for u in 0..rr {
                    let dst_off = u * nc + col0;
                    let src_off = u * strip;
                    fa[dst_off..dst_off + strip]
                        .copy_from_slice(&buf_a[src_off..src_off + strip]);
                }
            } else {
                for u in 0..rr - 1 {
                    let dst = &mut fa[u * nc + col0..u * nc + col0 + strip];
                    let lo = &buf_a[u * strip..(u + 1) * strip];
                    let hi = &buf_a[(u + rr) * strip..(u + rr + 1) * strip];
                    for ((d, &a), &b) in dst.iter_mut().zip(lo).zip(hi) {
                        *d = mod2::<M>(a + b);
                    }
                }
                let last = rr - 1;
                fa[last * nc + col0..last * nc + col0 + strip]
                    .copy_from_slice(&buf_a[last * strip..rr * strip]);
            }
        }
    }
    drop(fb);

    // 3) Invers rad-NTT på kun rr rader + kolonne-folding + samlet (nr*nc)^-1 * R^2 skalering
    let inv_n = mod_pow((nr as u64 * nc as u64) % m64, (M - 2) as u64, m64);
    let r2 = ((1u128 << 64) % M as u128) as u64;
    let scale_mont = ((inv_n * r2) % m64) as u32;

    let mut out = vec![0u32; rr * cc];
    for (u, (row, dst)) in fa
        .chunks_exact_mut(nc)
        .zip(out.chunks_exact_mut(cc))
        .enumerate()
    {
        let _ = u;
        if nc > 1 {
            ntt_inverse_raw_impl::<M, M_INV, 1>(row, 1, &roots);
        }
        if plan.cyclic_c {
            for (d, &v) in dst.iter_mut().zip(&row[..cc]) {
                *d = mont_mul_m::<M, M_INV>(v, scale_mont);
            }
        } else {
            for k in 0..cc - 1 {
                dst[k] = mont_mul_m::<M, M_INV>(mod2::<M>(row[k] + row[k + cc]), scale_mont);
            }
            dst[cc - 1] = mont_mul_m::<M, M_INV>(row[cc - 1], scale_mont);
        }
    }

    out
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
        plan.nr <= (1 << 23) && plan.nc <= (1 << 23),
        "Dimensjon for stor for 3-primtalls NTT (krever nr, nc <= 2^23)"
    );

    let m1_u128 = M1 as u128;
    let m12_u128 = m1_u128 * M2 as u128;
    let m123_u128 = m12_u128 * M3 as u128;
    assert!(
        max_coeff < m123_u128,
        "max_coeff overstiger 3-primtalls NTT-grensen (~7.87e25)"
    );

    let c1 = convolve_2d_mod::<M1, M1_INV>(
        &a,
        &b,
        r,
        c,
        min_a,
        min_b,
        span_a < M1 as u128,
        span_b < M1 as u128,
        plan,
    );
    let c2 = if max_coeff >= m1_u128 {
        Some(convolve_2d_mod::<M2, M2_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M2 as u128,
            span_b < M2 as u128,
            plan,
        ))
    } else {
        None
    };
    let c3 = if max_coeff >= m12_u128 {
        Some(convolve_2d_mod::<M3, M3_INV>(
            &a,
            &b,
            r,
            c,
            min_a,
            min_b,
            span_a < M3 as u128,
            span_b < M3 as u128,
            plan,
        ))
    } else {
        None
    };

    drop(a);
    drop(b);

    let inv_m1_m2 = mod_pow((M1 % M2) as u64, (M2 - 2) as u64, M2 as u64);
    let inv_m1_m2_mont = ((inv_m1_m2 << 32) % M2 as u64) as u32;
    let m12_u64 = M1 as u64 * M2 as u64;
    let inv_m12_m3 = mod_pow(m12_u64 % M3 as u64, (M3 - 2) as u64, M3 as u64);
    let inv_m12_m3_mont = ((inv_m12_m3 << 32) % M3 as u64) as u32;
    let m1_mod_m3_mont = (((M1 as u64 % M3 as u64) << 32) % M3 as u64) as u32;

    let mut best_val = 0u128;
    let mut best_u = 0usize;
    let mut best_j = 0usize;

    // Sekvensiell CRT- og maksimumsscanning over de ferdig foldede R*C cellene
    if !plan.transposed {
        match (c2.as_deref(), c3.as_deref()) {
            (None, _) => {
                let mut best32 = 0u32;
                for (u, row) in c1.chunks_exact(c).enumerate() {
                    for (j, &v) in row.iter().rev().enumerate() {
                        if v > best32 {
                            best32 = v;
                            best_u = u;
                            best_j = j;
                        }
                    }
                }
                best_val = best32 as u128;
            }
            (Some(c2), None) => {
                let mut best64 = 0u64;
                for (u, (r1_row, r2_row)) in c1.chunks_exact(c).zip(c2.chunks_exact(c)).enumerate()
                {
                    for (j, (&r1, &r2)) in r1_row.iter().rev().zip(r2_row.iter().rev()).enumerate()
                    {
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
                        if val > best64 {
                            best64 = val;
                            best_u = u;
                            best_j = j;
                        }
                    }
                }
                best_val = best64 as u128;
            }
            (Some(c2), Some(c3)) => {
                for (u, ((r1_row, r2_row), r3_row)) in c1
                    .chunks_exact(c)
                    .zip(c2.chunks_exact(c))
                    .zip(c3.chunks_exact(c))
                    .enumerate()
                {
                    for (j, ((&r1, &r2), &r3)) in r1_row
                        .iter()
                        .rev()
                        .zip(r2_row.iter().rev())
                        .zip(r3_row.iter().rev())
                        .enumerate()
                    {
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
                        let r1m3 = r1 % M3;
                        let t1m3 = t1 % M3;
                        let prod_m3 = mont_mul_m::<M3, M3_INV>(t1m3, m1_mod_m3_mont);
                        let mut x12m3 = r1m3 + prod_m3;
                        if x12m3 >= M3 {
                            x12m3 -= M3;
                        }
                        let diff2 = if r3 >= x12m3 { r3 - x12m3 } else { r3 + M3 - x12m3 };
                        let t2 = mont_mul_m::<M3, M3_INV>(diff2, inv_m12_m3_mont);
                        let val = x12 as u128 + m12_u128 * t2 as u128;
                        if val > best_val {
                            best_val = val;
                            best_u = u;
                            best_j = j;
                        }
                    }
                }
            }
        }
    } else {
        // Transponert oppslag: yttersløyfe over j = 0..C (u_t baklengs), innersløyfe over u = 0..R
        match (c2.as_deref(), c3.as_deref()) {
            (None, _) => {
                let mut best32 = 0u32;
                for (j, row) in c1.chunks_exact(r).rev().enumerate() {
                    for (u, &v) in row.iter().enumerate() {
                        if v >= best32 && (v > best32 || u < best_u) {
                            best32 = v;
                            best_u = u;
                            best_j = j;
                        }
                    }
                }
                best_val = best32 as u128;
            }
            (Some(c2), None) => {
                let mut best64 = 0u64;
                for (j, (r1_row, r2_row)) in c1
                    .chunks_exact(r)
                    .rev()
                    .zip(c2.chunks_exact(r).rev())
                    .enumerate()
                {
                    for (u, (&r1, &r2)) in r1_row.iter().zip(r2_row.iter()).enumerate() {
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
                        if val >= best64 && (val > best64 || u < best_u) {
                            best64 = val;
                            best_u = u;
                            best_j = j;
                        }
                    }
                }
                best_val = best64 as u128;
            }
            (Some(c2), Some(c3)) => {
                for (j, ((r1_row, r2_row), r3_row)) in c1
                    .chunks_exact(r)
                    .rev()
                    .zip(c2.chunks_exact(r).rev())
                    .zip(c3.chunks_exact(r).rev())
                    .enumerate()
                {
                    for (u, ((&r1, &r2), &r3)) in r1_row
                        .iter()
                        .zip(r2_row.iter())
                        .zip(r3_row.iter())
                        .enumerate()
                    {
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
                        let r1m3 = r1 % M3;
                        let t1m3 = t1 % M3;
                        let prod_m3 = mont_mul_m::<M3, M3_INV>(t1m3, m1_mod_m3_mont);
                        let mut x12m3 = r1m3 + prod_m3;
                        if x12m3 >= M3 {
                            x12m3 -= M3;
                        }
                        let diff2 = if r3 >= x12m3 { r3 - x12m3 } else { r3 + M3 - x12m3 };
                        let t2 = mont_mul_m::<M3, M3_INV>(diff2, inv_m12_m3_mont);
                        let val = x12 as u128 + m12_u128 * t2 as u128;
                        if val >= best_val && (val > best_val || u < best_u) {
                            best_val = val;
                            best_u = u;
                            best_j = j;
                        }
                    }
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
