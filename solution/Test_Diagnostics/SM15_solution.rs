use std::collections::HashMap;
use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const INV_SQRT2: f64 = 0.7071067811865475244;
const SQRT_2_PI: f64 = 0.79788456080286535588;
const HALF_PI: f64 = 0.5 * PI;
const HALF_LOG_PI: f64 = 0.57236494292470008707;
const HALF_LN_2PI: f64 = 0.91893853320467274178;

const LANCZOS_P: [f64; 9] = [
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

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn skip_ws(&mut self) {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        self.skip_ws();
        let mut v = 0usize;
        let len = self.buf.len();
        while self.pos < len {
            let b = self.buf[self.pos];
            if b <= b' ' {
                break;
            }
            v = v * 10 + (b - b'0') as usize;
            self.pos += 1;
        }
        v
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        self.skip_ws();
        let start = self.pos;
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        let s = unsafe { std::str::from_utf8_unchecked(&self.buf[start..self.pos]) };
        s.parse::<f64>().unwrap()
    }
}

#[inline]
fn cody_erfc(x: f64) -> f64 {
    if x < 0.46875 {
        let x2 = x * x;
        let num = (((1.85777706184603153e-1 * x2 + 3.16112374387056560e0) * x2
            + 1.13864154151050156e2)
            * x2
            + 3.77485237685302021e2)
            * x2
            + 3.20937758913846947e3;
        let den = (((x2 + 2.36012909523441209e1) * x2 + 2.44024637934444173e2) * x2
            + 1.28261652607737228e3)
            * x2
            + 2.84423683343917062e3;
        1.0 - x * num / den
    } else if x <= 4.0 {
        let num = (((((((2.15311535474403846e-8 * x + 5.64188496988670089e-1) * x
            + 8.88314979438837594e0)
            * x
            + 6.61191906371416295e1)
            * x
            + 2.98635138197400131e2)
            * x
            + 8.81952221241769090e2)
            * x
            + 1.71204761263407058e3)
            * x
            + 2.05107837782607147e3)
            * x
            + 1.23033935479799725e3;
        let den = (((((((x + 1.57449261107098347e1) * x + 1.17693950891312499e2) * x
            + 5.37181101862009858e2)
            * x
            + 1.62138957456669019e3)
            * x
            + 3.29079923573345963e3)
            * x
            + 4.36261909014324716e3)
            * x
            + 3.43936767414372164e3)
            * x
            + 1.23033935480374942e3;
        (-x * x).exp() * num / den
    } else if x < 26.543 {
        let z = 1.0 / (x * x);
        let num = ((((1.63153871373020978e-2 * z + 3.05326634961232344e-1) * z
            + 3.60344899949804439e-1)
            * z
            + 1.25781726111229246e-1)
            * z
            + 1.60837851487422766e-2)
            * z
            + 6.58749161529837803e-4;
        let den = ((((z + 2.56852019228982242e0) * z + 1.87295284992346047e0) * z
            + 5.27905102951428412e-1)
            * z
            + 6.05183413124413191e-2)
            * z
            + 2.33520497626869185e-3;
        (-x * x).exp() / x * (0.56418958354775628695 - z * num / den)
    } else {
        0.0
    }
}

#[inline]
fn lanczos_lgamma(z: f64) -> f64 {
    let zm1 = z - 1.0;
    let mut x = LANCZOS_P[0];
    for i in 1..9 {
        x += LANCZOS_P[i] / (zm1 + i as f64);
    }
    let t = zm1 + 7.5;
    HALF_LN_2PI + (zm1 + 0.5) * t.ln() - t + x.ln()
}

#[inline]
fn norm_inv_tail(q: f64) -> f64 {
    let z = if q < 0.02425 {
        let r = (-2.0 * q.ln()).sqrt();
        -((((( -7.784894002430293e-3 * r - 3.223964580411365e-1) * r - 2.400758277161838) * r
            - 2.549732539343734)
            * r
            + 4.374664141464968)
            * r
            + 2.938163982698783)
            / ((((7.784695709041462e-3 * r + 3.224671290700398e-1) * r + 2.445134137142996) * r
                + 3.754408661907416)
                * r
                + 1.0)
    } else {
        let r = 0.5 - q;
        let s = r * r;
        (((((-3.969683028665376e1 * s + 2.209460984245205e2) * s - 2.759285104469687e2) * s
            + 1.383577518672690e2)
            * s
            - 3.066479806614716e1)
            * s
            + 2.506628277459239)
            * r
            / (((((-5.447609879822406e1 * s + 1.615858368580409e2) * s - 1.556989798598866e2) * s
                + 6.680131188771972e1)
                * s
                - 1.328068155288572e1)
                * s
                + 1.0)
    };
    let err = cody_erfc(z * INV_SQRT2) - 2.0 * q;
    let u = err / (-SQRT_2_PI * (-0.5 * z * z).exp());
    z - u / (1.0 + 0.5 * z * u)
}

#[inline]
fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < 1e-30 {
        d = 1e-30;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..200 {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 1e-14 {
            return h;
        }
    }
    h
}

#[inline]
fn t_pval_betai_bt(df: f64, t: f64) -> (f64, f64) {
    let t2 = t * t;
    let a = 0.5 * df;
    let denom = df + t2;
    let x = df / denom;
    let omx = t2 / denom;
    let lgr = if a >= 30.0 {
        let ia = 1.0 / a;
        let ia2 = ia * ia;
        0.5 * a.ln() - 0.125 * ia + (1.0 / 192.0) * ia * ia2 - (1.0 / 640.0) * ia * ia2 * ia2
    } else {
        lanczos_lgamma(a + 0.5) - lanczos_lgamma(a)
    };
    let bt = (lgr - HALF_LOG_PI - a * (t2 / df).ln_1p() + 0.5 * omx.ln()).exp();
    let p = if x < (a + 1.0) / (a + 2.5) {
        bt * betacf(a, 0.5, x) / a
    } else {
        1.0 - bt * betacf(0.5, a, omx) * 2.0
    };
    (p, bt)
}

#[inline]
fn t_pval_fast(df: f64, t: f64) -> f64 {
    if t <= 0.0 {
        return 1.0;
    }
    if df >= 35.0 {
        let a = df - 0.5;
        let b = 48.0 * a * a;
        let z2 = a * ((t * t) / df).ln_1p();
        let z = z2.sqrt();
        let y = (((((-0.4 * z2 - 3.3) * z2 - 24.0) * z2 - 85.5)
            / (0.8 * z2 * z2 + 100.0 + b)
            + z2
            + 3.0)
            / b
            + 1.0)
            * z;
        cody_erfc(y * INV_SQRT2)
    } else {
        t_pval_betai_bt(df, t).0
    }
}

fn get_t_crit(
    df: usize,
    alpha: f64,
    z_cache: &mut HashMap<u64, f64>,
    tc_cache: &mut HashMap<(usize, u64), f64>,
) -> f64 {
    let abits = alpha.to_bits();
    let key = (df, abits);
    if let Some(&v) = tc_cache.get(&key) {
        return v;
    }
    if df == 2 {
        let res = (2.0 / (alpha * (2.0 - alpha)) - 2.0).sqrt();
        tc_cache.insert(key, res);
        return res;
    }

    let dff = df as f64;
    let a = 1.0 / (dff - 0.5);
    let b = 48.0 / (a * a);
    let mut c = ((20700.0 * a / b - 98.0) * a - 16.0) * a + 96.36;
    let d = ((94.5 / (b + c) - 3.0) / b + 1.0) * (a * HALF_PI).sqrt() * dff;
    let x = d * alpha;
    let mut y = x.powf(2.0 / dff);
    if y > 0.05 + a {
        let z = *z_cache
            .entry(abits)
            .or_insert_with(|| norm_inv_tail(0.5 * alpha));
        y = z * z;
        if df < 5 {
            c += 0.3 * (dff - 4.5) * (z + 0.6);
        }
        c = (((0.05 * d * z - 5.0) * z - 7.0) * z - 2.0) * z + b + c;
        y = (((((0.4 * y + 6.3) * y + 36.0) * y + 94.5) / c - y - 3.0) / b + 1.0) * z;
        y = (a * y * y).exp_m1();
    } else {
        y = ((1.0
            / (((dff + 6.0) / (dff * y) - 0.089 * d - 0.822) * (dff + 2.0) * 3.0)
            + 0.5 / (dff + 4.0))
            * y
            - 1.0)
            * (dff + 1.0)
            / (dff + 2.0)
            + 1.0 / y;
    }
    let mut t = (dff * y).sqrt();

    if df < 50 {
        let mut lo = 0.0f64;
        let mut hi = 1e300f64;
        for _ in 0..8 {
            let (pt, bt) = t_pval_betai_bt(dff, t);
            let err = pt - alpha;
            if err.abs() <= 1e-13 * alpha {
                break;
            }
            if err > 0.0 {
                lo = t;
            } else {
                hi = t;
            }
            let u = err * t / (-2.0 * bt);
            let dt = u / (1.0 + 0.5 * (dff + 1.0) * t * u / (dff + t * t));
            let mut t_new = t - dt;
            if !(lo < t_new && t_new < hi) {
                t_new = if hi < 1e200 { 0.5 * (lo + hi) } else { t * 2.0 };
            }
            if (t_new - t).abs() <= 1e-13 * t {
                t = t_new;
                break;
            }
            t = t_new;
        }
    }

    tc_cache.insert(key, t);
    t
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let q = sc.next_usize();
    let mut z_cache: HashMap<u64, f64> = HashMap::with_capacity(32);
    let mut tc_cache: HashMap<(usize, u64), f64> = HashMap::with_capacity(q.min(2048));
    let mut out = String::with_capacity(q * 48);

    for _ in 0..q {
        let n1 = sc.next_usize();
        let n2 = sc.next_usize();
        let s1 = sc.next_f64();
        let s2 = sc.next_f64();
        let alpha = sc.next_f64();

        let nu1 = (n1 - 1) as f64;
        let nu2 = (n2 - 1) as f64;
        let nup = n1 + n2 - 2;

        let inv_s = 1.0 / (s1 + s2);
        let r1 = s1 * inv_s;
        let r2 = s2 * inv_s;
        let w_sum = nu1 * r1 + nu2 * r2;
        let nu_eff = (w_sum * w_sum) / (nu1 * r1 * r1 + nu2 * r2 * r2);

        let (c, alpha_act) = if s1 == s2 {
            (1.0, alpha)
        } else {
            let c = if n1 == n2 {
                1.0
            } else {
                let n1_f = n1 as f64;
                let n2_f = n2 as f64;
                ((nup as f64 * (r1 * n2_f + r2 * n1_f)) / (w_sum * (n1_f + n2_f))).sqrt()
            };
            let t_crit = get_t_crit(nup, alpha, &mut z_cache, &mut tc_cache);
            (c, t_pval_fast(nu_eff, t_crit / c))
        };

        let cls = if alpha_act > 1.2 * alpha {
            "ANTI_CONSERVATIVE"
        } else if alpha_act < 0.8 * alpha {
            "CONSERVATIVE"
        } else {
            "NOMINAL"
        };

        writeln!(out, "{:.6} {:.6} {:.6} {}", c, nu_eff, alpha_act, cls).unwrap();
    }

    io::stdout().write_all(out.as_bytes()).unwrap();
}
