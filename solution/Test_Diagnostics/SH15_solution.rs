use std::f64::consts::PI;
use std::io::{self, Read, Write};

const HALF_LOG_PI: f64 = 0.5723649429247001;

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn skip_ws(&mut self) {
        let b = self.bytes;
        while self.pos < b.len() && b[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        self.skip_ws();
        let b = self.bytes;
        let mut v: usize = 0;
        while self.pos < b.len() && b[self.pos] > b' ' {
            v = v * 10 + (b[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        v
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let b = self.bytes;
        let neg = if self.pos < b.len() && b[self.pos] == b'-' {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut v: i64 = 0;
        while self.pos < b.len() && b[self.pos] > b' ' {
            v = v * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -v } else { v }
    }
}

#[inline]
fn ln_gamma(z: f64) -> f64 {
    const G: f64 = 7.0;
    const COEFFS: [f64; 9] = [
        0.99999999999980993,
        676.5203681218851,
        -1259.1392167224028,
        771.32342877765313,
        -176.61502916214059,
        12.507343278686905,
        -0.13857109526572012,
        9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    if z < 0.5 {
        PI.ln() - (PI * z).sin().ln() - ln_gamma(1.0 - z)
    } else {
        let z1 = z - 1.0;
        let mut x = COEFFS[0];
        for (i, &c) in COEFFS.iter().enumerate().skip(1) {
            x += c / (z1 + i as f64);
        }
        let t = z1 + G + 0.5;
        0.5 * (2.0 * PI).ln() + (z1 + 0.5) * t.ln() - t + x.ln()
    }
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=300 {
        let fm = m as f64;
        let m2 = 2.0 * fm;
        let aa = fm * (b - fm) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa = -(a + fm) * (qab + fm) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-15 {
            break;
        }
    }
    h
}

#[inline]
fn t_pval_sq(t2: f64, df: f64) -> f64 {
    if t2 <= 0.0 {
        return 1.0;
    }
    let a = 0.5 * df;
    let b = 0.5;
    let denom = df + t2;
    let x = df / denom;
    let y = t2 / denom;
    if x <= 0.0 {
        return 0.0;
    }
    if y <= 0.0 {
        return 1.0;
    }
    let lx = if y < 0.5 { (-y).ln_1p() } else { x.ln() };
    let ly = if x < 0.5 { (-x).ln_1p() } else { y.ln() };
    let bt = (ln_gamma(a + b) - ln_gamma(a) - HALF_LOG_PI + a * lx + b * ly).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(b, a, y) / b).clamp(0.0, 1.0)
    }
}

fn comb_u64(n: usize, k: usize) -> u64 {
    let k = k.min(n - k);
    let mut res: u128 = 1;
    for i in 1..=k {
        res = res * ((n - k + i) as u128) / (i as u128);
    }
    res as u64
}

fn build_sorted_buckets(arr: &[i64], k_max: usize) -> Vec<Vec<i64>> {
    // O(2^m) linear two-pointer merge build — never sorts!
    let m = arr.len();
    let lim = m.min(k_max);
    let mut buckets: Vec<Vec<i64>> = (0..=lim).map(|_| Vec::new()).collect();
    buckets[0].push(0);
    let mut merged: Vec<i64> = Vec::new();

    for (idx, &v) in arr.iter().enumerate() {
        let top = (idx + 1).min(lim);
        for k in (1..=top).rev() {
            let (left, right) = buckets.split_at_mut(k);
            let prev = &left[k - 1];
            let cur = &mut right[0];
            if cur.is_empty() {
                cur.reserve(prev.len());
                for &s in prev {
                    cur.push(s + v);
                }
            } else {
                merged.clear();
                merged.reserve(cur.len() + prev.len());
                let mut i = 0usize;
                let mut j = 0usize;
                let nc = cur.len();
                let np = prev.len();
                while i < nc && j < np {
                    let a = cur[i];
                    let b = prev[j] + v;
                    if a <= b {
                        merged.push(a);
                        i += 1;
                    } else {
                        merged.push(b);
                        j += 1;
                    }
                }
                if i < nc {
                    merged.extend_from_slice(&cur[i..]);
                }
                while j < np {
                    merged.push(prev[j] + v);
                    j += 1;
                }
                std::mem::swap(cur, &mut merged);
            }
        }
    }
    buckets
}

#[inline]
fn count_ge(lb: &[i64], rb: &[i64], thr: i64) -> u64 {
    let nl = lb.len();
    let nr = rb.len();
    if lb[nl - 1] + rb[nr - 1] < thr {
        return 0;
    }
    if lb[0] + rb[0] >= thr {
        return (nl as u64) * (nr as u64);
    }
    let i0 = lb.partition_point(|&u| u < thr - rb[nr - 1]);
    let i1 = lb.partition_point(|&u| u < thr - rb[0]);
    let mut ans = ((nl - i1) as u64) * (nr as u64);
    let span = i1 - i0;
    if span > 0 {
        if span * 20 < nr {
            let mut hi = nr;
            for &u in &lb[i0..i1] {
                let need = thr - u;
                hi = rb[..hi].partition_point(|&v| v < need);
                ans += (nr - hi) as u64;
            }
        } else {
            let mut j = nr;
            for &u in &lb[i0..i1] {
                let need = thr - u;
                while j > 0 && rb[j - 1] >= need {
                    j -= 1;
                }
                ans += (nr - j) as u64;
            }
        }
    }
    ans
}

#[inline]
fn count_le(lb: &[i64], rb: &[i64], thr: i64) -> u64 {
    let nl = lb.len();
    let nr = rb.len();
    if lb[0] + rb[0] > thr {
        return 0;
    }
    if lb[nl - 1] + rb[nr - 1] <= thr {
        return (nl as u64) * (nr as u64);
    }
    let j0 = lb.partition_point(|&u| u <= thr - rb[nr - 1]);
    let j1 = lb.partition_point(|&u| u <= thr - rb[0]);
    let mut ans = (j0 as u64) * (nr as u64);
    let span = j1 - j0;
    if span > 0 {
        if span * 20 < nr {
            let mut hi = nr;
            for &u in &lb[j0..j1] {
                let lim = thr - u;
                hi = rb[..hi].partition_point(|&v| v <= lim);
                ans += hi as u64;
            }
        } else {
            let mut j = nr;
            for &u in &lb[j0..j1] {
                let lim = thr - u;
                while j > 0 && rb[j - 1] > lim {
                    j -= 1;
                }
                ans += j as u64;
            }
        }
    }
    ans
}

#[inline]
fn zfix(v: f64) -> f64 {
    if v > -5e-7 && v < 5e-7 {
        0.0
    } else {
        v
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let n1 = sc.next_usize();
    let n2 = sc.next_usize();
    let n = n1 + n2;

    let mut x = Vec::with_capacity(n1);
    let mut sx: i64 = 0;
    for _ in 0..n1 {
        let v = sc.next_i64();
        sx += v;
        x.push(v);
    }
    let mut y = Vec::with_capacity(n2);
    let mut sy: i64 = 0;
    for _ in 0..n2 {
        let v = sc.next_i64();
        sy += v;
        y.push(v);
    }

    let n1f = n1 as f64;
    let n2f = n2 as f64;
    let nf = n as f64;
    let mx = (sx as f64) / n1f;
    let my = (sy as f64) / n2f;
    let ssx: f64 = x.iter().map(|&v| { let d = v as f64 - mx; d * d }).sum();
    let ssy: f64 = y.iter().map(|&v| { let d = v as f64 - my; d * d }).sum();
    let sp2 = (ssx + ssy) / (nf - 2.0);
    let t_stud = (mx - my) / (sp2 * (1.0 / n1f + 1.0 / n2f)).sqrt();
    let p_stud = t_pval_sq(t_stud * t_stud, nf - 2.0);

    let denom = comb_u64(n, n1);
    let s_tot = sx + sy;
    let ni = n as i64;
    let n1i = n1 as i64;
    let t_abs = (ni * sx - n1i * s_tot).abs();

    let cnt: u64 = if t_abs == 0 {
        denom
    } else {
        let s_hi = (n1i * s_tot + t_abs + ni - 1).div_euclid(ni);
        let s_lo = (n1i * s_tot - t_abs).div_euclid(ni);

        let mut a = Vec::with_capacity(n);
        a.extend_from_slice(&x);
        a.extend_from_slice(&y);
        a.sort_unstable();

        let (k_target, hi_t, lo_t, mult): (usize, i64, i64, u64) = if n1 == n2 {
            let med = a[n >> 1];
            let e = if a[n - 1] - med >= med - a[0] {
                a.pop().unwrap()
            } else {
                a.remove(0)
            };
            (n1 - 1, s_hi - e, s_lo - e, 2)
        } else if n1 <= n2 {
            (n1, s_hi, s_lo, 1)
        } else {
            (n2, s_tot - s_lo, s_tot - s_hi, 1)
        };

        let m = a.len();
        let ml = m / 2;
        let mr = m - ml;
        let st = ml / 2;
        let r_arr = &a[st..st + mr];
        let mut l_arr = Vec::with_capacity(ml);
        l_arr.extend_from_slice(&a[..st]);
        l_arr.extend_from_slice(&a[st + mr..]);

        let l_b = build_sorted_buckets(&l_arr, k_target);
        let r_b = build_sorted_buckets(r_arr, k_target);

        let k_min = k_target.saturating_sub(mr);
        let k_max = ml.min(k_target);
        let mut tot_c: u64 = 0;
        for k in k_min..=k_max {
            let lb = &l_b[k];
            let rb = &r_b[k_target - k];
            tot_c += count_ge(lb, rb, hi_t) + count_le(lb, rb, lo_t);
        }
        mult * tot_c
    };

    let p_perm = (cnt as f64) / (denom as f64);
    let abs_diff = (p_perm - p_stud).abs();
    let out = format!(
        "{} {} {:.6} {:.6} {:.6} {:.6}\n",
        cnt,
        denom,
        zfix(p_perm),
        zfix(t_stud),
        zfix(p_stud),
        zfix(abs_diff)
    );
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
