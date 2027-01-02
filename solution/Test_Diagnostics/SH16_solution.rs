use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::io::{self, Read, Write};

const HALF_LOG_PI: f64 = 0.5723649429247001;
const JB_CRIT_05: f64 = 5.9914645471079785;
const Z2_CRIT_05: f64 = 3.841458820694124;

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
    fn next_token(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.pos;
        let b = self.bytes;
        while self.pos < b.len() && b[self.pos] > b' ' {
            self.pos += 1;
        }
        &b[start..self.pos]
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        let t = self.next_token();
        let mut v: usize = 0;
        for &ch in t {
            v = v * 10 + (ch - b'0') as usize;
        }
        v
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        let t = self.next_token();
        std::str::from_utf8(t).unwrap().parse::<f64>().unwrap()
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

fn gammaq_half(x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let a = 0.5;
    if x < 1.5 {
        let mut ap = a;
        let mut del = 1.0 / a;
        let mut sum = del;
        for _ in 0..200 {
            ap += 1.0;
            del *= x / ap;
            sum += del;
            if del.abs() < sum.abs() * 1e-15 {
                break;
            }
        }
        (1.0 - sum * (-x + a * x.ln() - HALF_LOG_PI).exp()).clamp(0.0, 1.0)
    } else {
        const FPMIN: f64 = 1e-300;
        let mut b = x + 0.5;
        let mut c = 1.0 / FPMIN;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..=200 {
            let fi = i as f64;
            let an = -fi * (fi - a);
            b += 2.0;
            d = an * d + b;
            if d.abs() < FPMIN {
                d = FPMIN;
            }
            c = b + an / c;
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
        ((-x + a * x.ln() - HALF_LOG_PI).exp() * h).clamp(0.0, 1.0)
    }
}

#[inline]
fn erfc_nonneg(x: f64) -> f64 {
    gammaq_half(x * x)
}

#[inline]
fn norm_two_sided_p(z_abs: f64) -> f64 {
    erfc_nonneg(z_abs * FRAC_1_SQRT_2)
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
fn betai_xy(a: f64, b: f64, x: f64, y: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if y <= 0.0 {
        return 1.0;
    }
    let lx = if y < 0.5 { (-y).ln_1p() } else { x.ln() };
    let ly = if x < 0.5 { (-x).ln_1p() } else { y.ln() };
    let bt = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * lx + b * ly).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(b, a, y) / b).clamp(0.0, 1.0)
    }
}

#[inline]
fn t_pval_sq(t2: f64, df: f64) -> f64 {
    if t2 <= 0.0 {
        return 1.0;
    }
    let denom = df + t2;
    betai_xy(0.5 * df, 0.5, df / denom, t2 / denom)
}

#[inline]
fn f_pval(f_val: f64, df1: f64, df2: f64) -> f64 {
    if f_val <= 0.0 {
        return 1.0;
    }
    let d1f = df1 * f_val;
    let denom = df2 + d1f;
    betai_xy(0.5 * df2, 0.5 * df1, df2 / denom, d1f / denom)
}

fn chi2_sf(x: f64, df: usize) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let hx = 0.5 * x;
    let ex = (-hx).exp();
    match df {
        2 => ex,
        4 => (1.0 + hx) * ex,
        3 => erfc_nonneg(hx.sqrt()) + (2.0 * x / PI).sqrt() * ex,
        5 => erfc_nonneg(hx.sqrt()) + (2.0 * x / PI).sqrt() * (1.0 + x / 3.0) * ex,
        _ => {
            if df & 1 == 1 {
                let mut res = erfc_nonneg(hx.sqrt());
                let mut term = (2.0 * x / PI).sqrt() * ex;
                res += term;
                let mut k = 3usize;
                while k < df {
                    term *= x / (k as f64);
                    res += term;
                    k += 2;
                }
                res.clamp(0.0, 1.0)
            } else {
                let mut res = ex;
                let mut term = ex;
                let mut k = 2usize;
                while k < df {
                    term *= x / (k as f64);
                    res += term;
                    k += 2;
                }
                res.clamp(0.0, 1.0)
            }
        }
    }
}

#[inline]
fn median_sorted(s: &[f64]) -> f64 {
    let n = s.len();
    let h = n >> 1;
    if n & 1 == 1 {
        s[h]
    } else {
        0.5 * (s[h - 1] + s[h])
    }
}

fn bf_from_sorted(s: &[f64]) -> (usize, f64, f64) {
    let n = s.len();
    let nf = n as f64;
    let h = n >> 1;
    let med = median_sorted(s);
    let mut su2 = 0.0_f64;
    let mut lo = 0.0_f64;
    for &v in &s[..h] {
        lo += v;
        let u = v - med;
        su2 += u * u;
    }
    let mut hi = 0.0_f64;
    for &v in &s[n - h..] {
        hi += v;
        let u = v - med;
        su2 += u * u;
    }
    let sd = hi - lo;
    let md = sd / nf;
    let ssd = (su2 - sd * md).max(0.0);
    (n, md, ssd)
}

fn bf_hetero_sorted(sorted_groups: &[&[f64]]) -> bool {
    let k = sorted_groups.len();
    let mut ns = [0usize; 8];
    let mut ms = [0.0_f64; 8];
    let mut ssw = 0.0_f64;
    let mut n_tot = 0usize;
    for (gi, g) in sorted_groups.iter().enumerate() {
        let (ng, mg, ssd) = bf_from_sorted(g);
        ns[gi] = ng;
        ms[gi] = mg;
        ssw += ssd;
        n_tot += ng;
    }
    let df1 = (k - 1) as f64;
    let df2 = (n_tot - k) as f64;
    if ssw <= 0.0 {
        for i in 1..k {
            if (ms[i] - ms[0]).abs() > 1e-12 {
                return true;
            }
        }
        return false;
    }
    if k == 2 {
        let dm = ms[0] - ms[1];
        let f_val = (ns[0] as f64 * ns[1] as f64 * df2 * dm * dm) / (n_tot as f64 * ssw);
        if f_val <= Z2_CRIT_05 {
            return false;
        }
        return t_pval_sq(f_val, df2) < 0.05;
    }
    let mut gm = 0.0_f64;
    for i in 0..k {
        gm += (ns[i] as f64) * ms[i];
    }
    gm /= n_tot as f64;
    let mut ssb = 0.0_f64;
    for i in 0..k {
        let d = ms[i] - gm;
        ssb += (ns[i] as f64) * d * d;
    }
    f_pval((ssb / df1) / (ssw / df2), df1, df2) < 0.05
}

fn check_jb_and_outlier(r: &[f64]) -> (bool, bool) {
    let n = r.len();
    let nf = n as f64;
    let rb = r.iter().sum::<f64>() / nf;
    let mut m2 = 0.0_f64;
    let mut m3 = 0.0_f64;
    let mut m4 = 0.0_f64;
    for &v in r {
        let z = v - rb;
        let z2 = z * z;
        m2 += z2;
        m3 += z2 * z;
        m4 += z2 * z2;
    }
    let mu2 = m2 / nf;
    let mu3 = m3 / nf;
    let mu4 = m4 / nf;
    let skew = mu3 / (mu2 * mu2.sqrt());
    let kurt = mu4 / (mu2 * mu2) - 3.0;
    let non_normal = (nf / 6.0) * (skew * skew + 0.25 * kurt * kurt) > JB_CRIT_05;

    let mut rs = r.to_vec();
    rs.sort_unstable_by(f64::total_cmp);
    let med = median_sorted(&rs);
    let max_dev = (med - rs[0]).max(rs[n - 1] - med);

    // O(n) outward two-pointer merge from median to find MAD without sorting devs
    let h = n >> 1;
    let mad = if n & 1 == 1 {
        let mut l = h as isize - 1;
        let mut ri = h + 1;
        let mut val = 0.0_f64;
        for _ in 0..h {
            let dl = if l >= 0 { med - rs[l as usize] } else { f64::INFINITY };
            let dr = if ri < n { rs[ri] - med } else { f64::INFINITY };
            if dl <= dr {
                val = dl;
                l -= 1;
            } else {
                val = dr;
                ri += 1;
            }
        }
        val
    } else {
        let mut l = h as isize - 1;
        let mut ri = h;
        let mut prev_v = 0.0_f64;
        let mut cur_v = 0.0_f64;
        for _ in 0..=h {
            prev_v = cur_v;
            let dl = if l >= 0 { med - rs[l as usize] } else { f64::INFINITY };
            let dr = if ri < n { rs[ri] - med } else { f64::INFINITY };
            if dl <= dr {
                cur_v = dl;
                l -= 1;
            } else {
                cur_v = dr;
                ri += 1;
            }
        }
        0.5 * (prev_v + cur_v)
    };
    let outlier = if mad <= 0.0 {
        max_dev > 0.0
    } else {
        0.6745 * max_dev > 3.5 * mad
    };
    (non_normal, outlier)
}

fn midranks_sorted_pair(sx: &[f64], sy: &[f64]) -> (Vec<f64>, Vec<f64>, f64) {
    let n1 = sx.len();
    let n2 = sy.len();
    let mut rx = vec![0.0_f64; n1];
    let mut ry = vec![0.0_f64; n2];
    let mut i = 0usize;
    let mut j = 0usize;
    let mut pos = 0usize;
    let mut t_sum = 0.0_f64;
    while i < n1 || j < n2 {
        let v = if j >= n2 || (i < n1 && sx[i] <= sy[j]) {
            sx[i]
        } else {
            sy[j]
        };
        let i0 = i;
        let j0 = j;
        while i < n1 && sx[i] - v <= 1e-9 {
            i += 1;
        }
        while j < n2 && sy[j] - v <= 1e-9 {
            j += 1;
        }
        let cnt = (i - i0) + (j - j0);
        let avg_r = pos as f64 + 0.5 * ((cnt + 1) as f64);
        for p in i0..i {
            rx[p] = avg_r;
        }
        for p in j0..j {
            ry[p] = avg_r;
        }
        if cnt > 1 {
            let cf = cnt as f64;
            t_sum += cf * (cf * cf - 1.0);
        }
        pos += cnt;
    }
    (rx, ry, t_sum)
}

fn midranks_sorted_single(s: &[f64]) -> Vec<f64> {
    let n = s.len();
    let mut r = vec![0.0_f64; n];
    let mut i = 0usize;
    while i < n {
        let v = s[i];
        let mut j = i + 1;
        while j < n && s[j] - v <= 1e-9 {
            j += 1;
        }
        let avg_r = 0.5 * ((i + 1 + j) as f64);
        for p in i..j {
            r[p] = avg_r;
        }
        i = j;
    }
    r
}

fn midranks_general(vals: &[f64]) -> (Vec<f64>, f64) {
    let n = vals.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by(|&a, &b| vals[a].total_cmp(&vals[b]));
    let mut ranks = vec![0.0_f64; n];
    let mut t_sum = 0.0_f64;
    let mut i = 0usize;
    while i < n {
        let v = vals[order[i]];
        let mut j = i + 1;
        while j < n && vals[order[j]] - v <= 1e-9 {
            j += 1;
        }
        let avg_r = 0.5 * ((i + 1 + j) as f64);
        for &idx in &order[i..j] {
            ranks[idx] = avg_r;
        }
        let cnt = j - i;
        if cnt > 1 {
            let cf = cnt as f64;
            t_sum += cf * (cf * cf - 1.0);
        }
        i = j;
    }
    (ranks, t_sum)
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let q = sc.next_usize();
    let alpha = sc.next_f64();
    let mut out = String::with_capacity(q * 64);

    for _ in 0..q {
        let design = sc.next_token();
        let (non_normal, hetero, outlier, autocorr, rec_test, p_naive, p_valid) = match design {
            b"TWO_INDEP" => {
                let n1 = sc.next_usize();
                let n2 = sc.next_usize();
                let mut x = Vec::with_capacity(n1);
                let mut sx_sum = 0.0_f64;
                for _ in 0..n1 {
                    let v = sc.next_f64();
                    sx_sum += v;
                    x.push(v);
                }
                let mut y = Vec::with_capacity(n2);
                let mut sy_sum = 0.0_f64;
                for _ in 0..n2 {
                    let v = sc.next_f64();
                    sy_sum += v;
                    y.push(v);
                }
                let n1f = n1 as f64;
                let n2f = n2 as f64;
                let n_tot = n1 + n2;
                let df = (n_tot - 2) as f64;
                let mx = sx_sum / n1f;
                let my = sy_sum / n2f;

                let mut r = Vec::with_capacity(n_tot);
                let mut ssx = 0.0_f64;
                let mut ac_num = 0.0_f64;
                let mut prev = x[0] - mx;
                r.push(prev);
                ssx += prev * prev;
                for &v in &x[1..] {
                    let cur = v - mx;
                    r.push(cur);
                    ssx += cur * cur;
                    ac_num += prev * cur;
                    prev = cur;
                }
                let mut ssy = 0.0_f64;
                prev = y[0] - my;
                r.push(prev);
                ssy += prev * prev;
                for &v in &y[1..] {
                    let cur = v - my;
                    r.push(cur);
                    ssy += cur * cur;
                    ac_num += prev * cur;
                    prev = cur;
                }

                let diff = mx - my;
                let sp2 = (ssx + ssy) / df;
                let t2_naive = (diff * diff) / (sp2 * (1.0 / n1f + 1.0 / n2f));
                let p_naive = t_pval_sq(t2_naive, df);

                let (nn, outl) = check_jb_and_outlier(&r);
                x.sort_unstable_by(f64::total_cmp);
                y.sort_unstable_by(f64::total_cmp);
                let het = bf_hetero_sorted(&[&x, &y]);
                let ac_den = ssx + ssy;
                let ac = ac_num * ac_num * df > 4.0 * ac_den * ac_den;

                let (rec, pv) = if ac {
                    let rho1 = ac_num / ac_den;
                    let fac = (1.0 - rho1) / (1.0 + rho1);
                    let df_eff = (df * fac).max(2.0);
                    ("EFFECTIVE_N_TEST", t_pval_sq(t2_naive * fac, df_eff))
                } else if nn || outl {
                    let (rx_p, ry_p, t_sum) = midranks_sorted_pair(&x, &y);
                    if het {
                        let rx_i = midranks_sorted_single(&x);
                        let ry_i = midranks_sorted_single(&y);
                        let rb1 = rx_p.iter().sum::<f64>() / n1f;
                        let rb2 = ry_p.iter().sum::<f64>() / n2f;
                        let c1 = rb1 - 0.5 * (n1f + 1.0);
                        let c2 = rb2 - 0.5 * (n2f + 1.0);
                        let s1_sq = rx_p
                            .iter()
                            .zip(rx_i.iter())
                            .map(|(&a, &b)| {
                                let d = a - b - c1;
                                d * d
                            })
                            .sum::<f64>()
                            / (n1f - 1.0);
                        let s2_sq = ry_p
                            .iter()
                            .zip(ry_i.iter())
                            .map(|(&a, &b)| {
                                let d = a - b - c2;
                                d * d
                            })
                            .sum::<f64>()
                            / (n2f - 1.0);
                        let v1 = s1_sq / (n1f * n2f * n2f);
                        let v2 = s2_sq / (n2f * n1f * n1f);
                        let vt = v1 + v2;
                        let pv = if vt <= 0.0 {
                            if rb1 != rb2 { 0.0 } else { 1.0 }
                        } else {
                            let d_bm = (rb2 - rb1) / (n_tot as f64);
                            let df_bm = (vt * vt) / (v1 * v1 / (n1f - 1.0) + v2 * v2 / (n2f - 1.0));
                            t_pval_sq((d_bm * d_bm) / vt, df_bm)
                        };
                        ("BRUNNER_MUNZEL", pv)
                    } else {
                        let nf = n_tot as f64;
                        let u1 = rx_p.iter().sum::<f64>() - 0.5 * n1f * (n1f + 1.0);
                        let var = (n1f * n2f / 12.0) * (nf + 1.0 - t_sum / (nf * (nf - 1.0)));
                        let pv = if var <= 0.0 {
                            1.0
                        } else {
                            norm_two_sided_p((u1 - 0.5 * n1f * n2f).abs() / var.sqrt())
                        };
                        ("MANN_WHITNEY", pv)
                    }
                } else if het {
                    let a1 = ssx / (n1f * (n1f - 1.0));
                    let a2 = ssy / (n2f * (n2f - 1.0));
                    let se2 = a1 + a2;
                    let df_w = (se2 * se2) / (a1 * a1 / (n1f - 1.0) + a2 * a2 / (n2f - 1.0));
                    ("WELCH_T", t_pval_sq((diff * diff) / se2, df_w))
                } else {
                    ("STUDENT_T", p_naive)
                };
                (nn, het, outl, ac, rec, p_naive, pv)
            }

            b"PAIRED" => {
                let n = sc.next_usize();
                let mut x = Vec::with_capacity(n);
                for _ in 0..n {
                    x.push(sc.next_f64());
                }
                let mut d = Vec::with_capacity(n);
                let mut sd_sum = 0.0_f64;
                for &xi in &x {
                    let di = xi - sc.next_f64();
                    sd_sum += di;
                    d.push(di);
                }
                let nf = n as f64;
                let df = nf - 1.0;
                let md = sd_sum / nf;
                let mut r = Vec::with_capacity(n);
                let mut prev = d[0] - md;
                r.push(prev);
                let mut ssd = prev * prev;
                let mut ac_num = 0.0_f64;
                for &di in &d[1..] {
                    let cur = di - md;
                    r.push(cur);
                    ssd += cur * cur;
                    ac_num += prev * cur;
                    prev = cur;
                }
                let t2_naive = (md * md * nf * df) / ssd;
                let p_naive = t_pval_sq(t2_naive, df);

                let (nn, outl) = check_jb_and_outlier(&r);
                let het = false;
                let ac = ac_num * ac_num * df > 4.0 * ssd * ssd;

                let (rec, pv) = if ac {
                    let rho1 = ac_num / ssd;
                    let fac = (1.0 - rho1) / (1.0 + rho1);
                    let df_eff = (df * fac).max(2.0);
                    ("EFFECTIVE_N_TEST", t_pval_sq(t2_naive * fac, df_eff))
                } else if nn || outl {
                    let mut nz: Vec<(f64, bool)> = d
                        .iter()
                        .copied()
                        .filter(|&v| v.abs() > 1e-9)
                        .map(|v| (v.abs(), v > 0.0))
                        .collect();
                    let m = nz.len();
                    let pv = if m == 0 {
                        1.0
                    } else {
                        nz.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                        let mut w_plus = 0.0_f64;
                        let mut t_sum = 0.0_f64;
                        let mut i = 0usize;
                        while i < m {
                            let val = nz[i].0;
                            let mut j = i + 1;
                            let mut pos_cnt = nz[i].1 as usize;
                            while j < m && nz[j].0 - val <= 1e-9 {
                                pos_cnt += nz[j].1 as usize;
                                j += 1;
                            }
                            let avg_r = 0.5 * ((i + 1 + j) as f64);
                            w_plus += (pos_cnt as f64) * avg_r;
                            let cnt = j - i;
                            if cnt > 1 {
                                let cf = cnt as f64;
                                t_sum += cf * (cf * cf - 1.0);
                            }
                            i = j;
                        }
                        let mf = m as f64;
                        let mu = 0.25 * mf * (mf + 1.0);
                        let var = (mf * (mf + 1.0) * (2.0 * mf + 1.0) - 0.5 * t_sum) / 24.0;
                        if var <= 0.0 {
                            1.0
                        } else {
                            norm_two_sided_p((w_plus - mu).abs() / var.sqrt())
                        }
                    };
                    ("WILCOXON_SIGNED_RANK", pv)
                } else {
                    ("PAIRED_T", p_naive)
                };
                (nn, het, outl, ac, rec, p_naive, pv)
            }

            b"K_INDEP" => {
                let k = sc.next_usize();
                let mut sorted_groups: Vec<Vec<f64>> = Vec::with_capacity(k);
                let mut ns: Vec<usize> = Vec::with_capacity(k);
                let mut means: Vec<f64> = Vec::with_capacity(k);
                let mut sss: Vec<f64> = Vec::with_capacity(k);
                let mut r_all: Vec<f64> = Vec::new();
                let mut ac_num = 0.0_f64;
                let mut tot_sum = 0.0_f64;
                let mut n_tot = 0usize;
                for _ in 0..k {
                    let ng = sc.next_usize();
                    let mut g = Vec::with_capacity(ng);
                    let mut sg = 0.0_f64;
                    for _ in 0..ng {
                        let v = sc.next_f64();
                        sg += v;
                        g.push(v);
                    }
                    let ngf = ng as f64;
                    let mg = sg / ngf;
                    let mut prev = g[0] - mg;
                    r_all.push(prev);
                    let mut ssg = prev * prev;
                    for &v in &g[1..] {
                        let cur = v - mg;
                        r_all.push(cur);
                        ssg += cur * cur;
                        ac_num += prev * cur;
                        prev = cur;
                    }
                    g.sort_unstable_by(f64::total_cmp);
                    sorted_groups.push(g);
                    ns.push(ng);
                    means.push(mg);
                    sss.push(ssg);
                    tot_sum += sg;
                    n_tot += ng;
                }
                let nf = n_tot as f64;
                let gm = tot_sum / nf;
                let mut ssb = 0.0_f64;
                let mut ssw = 0.0_f64;
                for i in 0..k {
                    let d = means[i] - gm;
                    ssb += (ns[i] as f64) * d * d;
                    ssw += sss[i];
                }
                let df1 = (k - 1) as f64;
                let df2 = (n_tot - k) as f64;
                let f_naive = (ssb / df1) / (ssw / df2);
                let p_naive = f_pval(f_naive, df1, df2);

                let (nn, outl) = check_jb_and_outlier(&r_all);
                let slice_refs: Vec<&[f64]> = sorted_groups.iter().map(|g| g.as_slice()).collect();
                let het = bf_hetero_sorted(&slice_refs);
                let ac = ac_num * ac_num * df2 > 4.0 * ssw * ssw;

                let (rec, pv) = if ac {
                    let rho1 = ac_num / ssw;
                    let fac = (1.0 - rho1) / (1.0 + rho1);
                    let df2_eff = (df2 * fac).max(2.0);
                    ("EFFECTIVE_N_TEST", f_pval(f_naive * fac, df1, df2_eff))
                } else if nn || outl {
                    let mut pairs: Vec<(f64, usize)> = Vec::with_capacity(n_tot);
                    for (gi, g) in sorted_groups.iter().enumerate() {
                        for &v in g {
                            pairs.push((v, gi));
                        }
                    }
                    pairs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                    let mut rsums = vec![0.0_f64; k];
                    let mut t_sum = 0.0_f64;
                    let mut i = 0usize;
                    while i < n_tot {
                        let v = pairs[i].0;
                        let mut j = i + 1;
                        while j < n_tot && pairs[j].0 - v <= 1e-9 {
                            j += 1;
                        }
                        let avg_r = 0.5 * ((i + 1 + j) as f64);
                        for p in &pairs[i..j] {
                            rsums[p.1] += avg_r;
                        }
                        let cnt = j - i;
                        if cnt > 1 {
                            let cf = cnt as f64;
                            t_sum += cf * (cf * cf - 1.0);
                        }
                        i = j;
                    }
                    let mut s_term = 0.0_f64;
                    for gi in 0..k {
                        s_term += rsums[gi] * rsums[gi] / (ns[gi] as f64);
                    }
                    let h_raw = (12.0 / (nf * (nf + 1.0))) * s_term - 3.0 * (nf + 1.0);
                    let tc = 1.0 - t_sum / (nf * (nf * nf - 1.0));
                    let h_stat = if tc > 0.0 { h_raw / tc } else { h_raw };
                    ("KRUSKAL_WALLIS", chi2_sf(h_stat, k - 1))
                } else if het {
                    let mut ws = [0.0_f64; 8];
                    let mut w_tot = 0.0_f64;
                    for i in 0..k {
                        let ngf = ns[i] as f64;
                        ws[i] = ngf * (ngf - 1.0) / sss[i];
                        w_tot += ws[i];
                    }
                    let mut xw = 0.0_f64;
                    for i in 0..k {
                        xw += ws[i] * means[i];
                    }
                    xw /= w_tot;
                    let mut num = 0.0_f64;
                    let mut lam = 0.0_f64;
                    for i in 0..k {
                        let dm = means[i] - xw;
                        num += ws[i] * dm * dm;
                        let r_w = 1.0 - ws[i] / w_tot;
                        lam += r_w * r_w / ((ns[i] - 1) as f64);
                    }
                    num /= df1;
                    let k2m1 = (k * k - 1) as f64;
                    let f_w = num / (1.0 + (2.0 * ((k - 2) as f64) / k2m1) * lam);
                    ("WELCH_ANOVA", f_pval(f_w, df1, k2m1 / (3.0 * lam)))
                } else {
                    ("ONEWAY_ANOVA", p_naive)
                };
                (nn, het, outl, ac, rec, p_naive, pv)
            }

            _ => {
                // CORR
                let n = sc.next_usize();
                let mut x = Vec::with_capacity(n);
                let mut sx_sum = 0.0_f64;
                for _ in 0..n {
                    let v = sc.next_f64();
                    sx_sum += v;
                    x.push(v);
                }
                let mut y = Vec::with_capacity(n);
                let mut sy_sum = 0.0_f64;
                for _ in 0..n {
                    let v = sc.next_f64();
                    sy_sum += v;
                    y.push(v);
                }
                let nf = n as f64;
                let df = nf - 2.0;
                let mx = sx_sum / nf;
                let my = sy_sum / nf;
                let mut sxx = 0.0_f64;
                let mut syy = 0.0_f64;
                let mut sxy = 0.0_f64;
                for i in 0..n {
                    let dx = x[i] - mx;
                    let dy = y[i] - my;
                    sxx += dx * dx;
                    syy += dy * dy;
                    sxy += dx * dy;
                }
                let rp = sxy / (sxx * syy).sqrt();
                let rp2 = rp * rp;
                let (t2_naive, p_naive) = if rp2 >= 1.0 {
                    (1e300, 0.0)
                } else {
                    let t2 = rp2 * df / (1.0 - rp2);
                    (t2, t_pval_sq(t2, df))
                };

                let b1 = sxy / sxx;
                let mut r = Vec::with_capacity(n);
                let mut prev = (y[0] - my) - b1 * (x[0] - mx);
                r.push(prev);
                let mut ac_den = prev * prev;
                let mut ac_num = 0.0_f64;
                for i in 1..n {
                    let cur = (y[i] - my) - b1 * (x[i] - mx);
                    r.push(cur);
                    ac_den += cur * cur;
                    ac_num += prev * cur;
                    prev = cur;
                }

                let (nn, outl) = check_jb_and_outlier(&r);
                let mut order_x: Vec<usize> = (0..n).collect();
                order_x.sort_by(|&a, &b| x[a].total_cmp(&x[b]));
                let half = n >> 1;
                let mut r_lo: Vec<f64> = order_x[..half].iter().map(|&i| r[i]).collect();
                let mut r_hi: Vec<f64> = order_x[half..].iter().map(|&i| r[i]).collect();
                r_lo.sort_unstable_by(f64::total_cmp);
                r_hi.sort_unstable_by(f64::total_cmp);
                let het = bf_hetero_sorted(&[&r_lo, &r_hi]);
                let ac = ac_num * ac_num * (nf - 1.0) > 4.0 * ac_den * ac_den;

                let (rec, pv) = if ac {
                    let rho1 = ac_num / ac_den;
                    let fac = (1.0 - rho1) / (1.0 + rho1);
                    let df_eff = (df * fac).max(2.0);
                    ("EFFECTIVE_N_TEST", t_pval_sq(t2_naive * fac, df_eff))
                } else if nn || outl || het {
                    let (rx, _) = midranks_general(&x);
                    let (ry, _) = midranks_general(&y);
                    let m = 0.5 * (nf + 1.0);
                    let mut sx2 = 0.0_f64;
                    let mut sy2 = 0.0_f64;
                    let mut sxy2 = 0.0_f64;
                    for i in 0..n {
                        let da = rx[i] - m;
                        let db = ry[i] - m;
                        sx2 += da * da;
                        sy2 += db * db;
                        sxy2 += da * db;
                    }
                    let pv = if sx2 <= 0.0 || sy2 <= 0.0 {
                        1.0
                    } else {
                        let rs = sxy2 / (sx2 * sy2).sqrt();
                        let rs2 = rs * rs;
                        if rs2 >= 1.0 {
                            0.0
                        } else {
                            t_pval_sq(rs2 * df / (1.0 - rs2), df)
                        }
                    };
                    ("SPEARMAN_RHO", pv)
                } else {
                    ("PEARSON_R", p_naive)
                };
                (nn, het, outl, ac, rec, p_naive, pv)
            }
        };

        let mut any = false;
        if non_normal {
            out.push_str("NON_NORMAL");
            any = true;
        }
        if hetero {
            if any {
                out.push(',');
            }
            out.push_str("HETERO");
            any = true;
        }
        if outlier {
            if any {
                out.push(',');
            }
            out.push_str("OUTLIER");
            any = true;
        }
        if autocorr {
            if any {
                out.push(',');
            }
            out.push_str("AUTOCORR");
            any = true;
        }
        if !any {
            out.push_str("NONE");
        }
        let flipped = ((p_naive < alpha) != (p_valid < alpha)) as u8;
        use std::fmt::Write as _;
        writeln!(out, " {} {:.6} {:.6} {}", rec_test, p_naive, p_valid, flipped).unwrap();
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
