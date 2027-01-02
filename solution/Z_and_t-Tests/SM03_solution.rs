use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

const LOG_SQRT_PI: f64 = 0.5723649429247001;
const SQRT2PI: f64 = 2.5066282746310002;
const INV_SQRT2: f64 = std::f64::consts::FRAC_1_SQRT_2;

struct Scanner<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s,
            b: s.as_bytes(),
            i: 0,
        }
    }

    #[inline]
    fn next_token(&mut self) -> Option<&'a str> {
        let n = self.b.len();
        while self.i < n && self.b[self.i] <= b' ' {
            self.i += 1;
        }
        if self.i >= n {
            return None;
        }
        let start = self.i;
        while self.i < n && self.b[self.i] > b' ' {
            self.i += 1;
        }
        Some(&self.s[start..self.i])
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_token().unwrap().parse::<usize>().unwrap()
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        self.next_token().unwrap().parse::<f64>().unwrap()
    }
}

#[inline]
fn lgamma(x: f64) -> f64 {
    const COEF: [f64; 9] = [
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
    let z = x - 1.0;
    let mut acc = COEF[0];
    for (idx, &c) in COEF.iter().enumerate().skip(1) {
        acc += c / (z + idx as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + acc.ln()
}

fn erfc_cody(x: f64) -> f64 {
    let neg = x < 0.0;
    let y = x.abs();
    if y <= 0.46875 {
        const A: [f64; 5] = [
            3.16112374387056560e00,
            1.13864154151050156e02,
            3.77485237685302021e02,
            3.20937758913846947e03,
            1.85777706184603153e-1,
        ];
        const B: [f64; 4] = [
            2.36012909523441209e01,
            2.44024637934444173e02,
            1.28261652607737228e03,
            2.84423683343917062e03,
        ];
        let ysq = y * y;
        let mut xnum = A[4] * ysq;
        let mut xden = ysq;
        for i in 0..3 {
            xnum = (xnum + A[i]) * ysq;
            xden = (xden + B[i]) * ysq;
        }
        let res = y * (xnum + A[3]) / (xden + B[3]);
        if neg { 1.0 + res } else { 1.0 - res }
    } else if y <= 4.0 {
        const C: [f64; 9] = [
            5.64188496988670089e-1,
            8.88314979438837594e00,
            6.61191906371416295e01,
            2.98635138197400131e02,
            8.81952221241769090e02,
            1.71204761263407058e03,
            2.05107837782607147e03,
            1.23033935479799725e03,
            2.15311535474403846e-8,
        ];
        const D: [f64; 8] = [
            1.57449261107098347e01,
            1.17693950891312499e02,
            5.37181101862009858e02,
            1.62138957456669019e03,
            3.29079923573345963e03,
            4.36261909014324716e03,
            3.43936767414372164e03,
            1.23033935480374942e03,
        ];
        let mut xnum = C[8] * y;
        let mut xden = y;
        for i in 0..7 {
            xnum = (xnum + C[i]) * y;
            xden = (xden + D[i]) * y;
        }
        let mut res = (xnum + C[7]) / (xden + D[7]);
        let ysq = (y * 16.0).floor() / 16.0;
        let dl = (y - ysq) * (y + ysq);
        res *= (-ysq * ysq).exp() * (-dl).exp();
        if neg { 2.0 - res } else { res }
    } else if y >= 26.543 {
        if neg { 2.0 } else { 0.0 }
    } else {
        const P: [f64; 6] = [
            3.05326634961232344e-1,
            3.60344899949804439e-1,
            1.25781726111229246e-1,
            1.60837851487422766e-2,
            6.58749161529837803e-4,
            1.63153871373020978e-2,
        ];
        const Q: [f64; 5] = [
            2.56852019228982242e00,
            1.87295284992346047e00,
            5.27905102951428412e-1,
            6.05183413124413191e-2,
            2.33520497626869185e-3,
        ];
        let ysq = 1.0 / (y * y);
        let mut xnum = P[5] * ysq;
        let mut xden = ysq;
        for i in 0..4 {
            xnum = (xnum + P[i]) * ysq;
            xden = (xden + Q[i]) * ysq;
        }
        let mut res = ysq * (xnum + P[4]) / (xden + Q[4]);
        res = (0.564189583547756286948 - res) / y;
        let ysq = (y * 16.0).floor() / 16.0;
        let dl = (y - ysq) * (y + ysq);
        res *= (-ysq * ysq).exp() * (-dl).exp();
        if neg { 2.0 - res } else { res }
    }
}

fn norm_ppf_upper(q: f64) -> f64 {
    if q == 0.5 {
        return 0.0;
    }
    let z = if q < 0.02425 {
        let r = (-2.0 * q.ln()).sqrt();
        -((((((-7.784894002430293e-3 * r - 3.223964580411365e-1) * r - 2.400758277161838) * r
            - 2.549732539343734)
            * r
            + 4.374664141464968)
            * r
            + 2.938163982698783)
            / ((((7.784695709041462e-3 * r + 3.224671290700398e-1) * r + 2.445134137142996) * r
                + 3.754408661907416)
                * r
                + 1.0))
    } else {
        let p = 0.5 - q;
        let r = p * p;
        p * (((((-3.969683028665376e1 * r + 2.209460984245205e2) * r - 2.759285104469687e2) * r
            + 1.383577518672690e2)
            * r
            - 3.066479806614716e1)
            * r
            + 2.506628277459239)
            / (((((-5.447609879822406e1 * r + 1.615858368580409e2) * r - 1.556989798598866e2) * r
                + 6.680131188771972e1)
                * r
                - 1.328068155288572e1)
                * r
                + 1.0)
    };
    let err = 0.5 * erfc_cody(z * INV_SQRT2) - q;
    let u = -err * SQRT2PI * (0.5 * z * z).exp();
    z - u / (1.0 + 0.5 * z * u)
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0_f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < 1e-30 {
        d = 1e-30;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=200 {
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
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 3e-15 {
            break;
        }
    }
    h
}

fn t_pval(t: f64, nu: f64, log_b: f64) -> f64 {
    if t == 0.0 {
        return 1.0;
    }
    let a = 0.5 * nu;
    let t2 = t * t;
    let denom = nu + t2;
    let x = nu / denom;
    let y = t2 / denom;
    let lx = if y < 0.5 { (-y).ln_1p() } else { x.ln() };
    let ly = if x < 0.5 { (-x).ln_1p() } else { y.ln() };
    let bt = (a * lx + 0.5 * ly - log_b).exp();
    if x < (a + 1.0) / (a + 2.5) {
        bt * betacf(a, 0.5, x) / a
    } else {
        1.0 - bt * betacf(0.5, a, y) * 2.0
    }
}

fn t_crit_halley(alpha_two: f64, nu: f64, log_b: f64) -> f64 {
    let mut t = if nu < 2.5 {
        let mut x0 = (0.5 * alpha_two * nu * log_b.exp()).powf(2.0 / nu);
        x0 = x0.clamp(1e-12, 0.9999);
        (nu * (1.0 - x0) / x0).sqrt()
    } else {
        let z = norm_ppf_upper(0.5 * alpha_two);
        let z2 = z * z;
        let inv = 1.0 / nu;
        z * (1.0
            + inv
                * ((z2 + 1.0) * 0.25
                    + inv
                        * (((5.0 * z2 + 16.0) * z2 + 3.0) / 96.0
                            + inv
                                * ((((3.0 * z2 + 19.0) * z2 + 17.0) * z2 - 15.0) / 384.0
                                    + inv
                                        * (((((79.0 * z2 + 776.0) * z2 + 1482.0) * z2 - 1920.0)
                                            * z2
                                            - 945.0)
                                            / 92160.0)))))
    };
    let log_c = -log_b - 0.5 * nu.ln();
    let mut lo = 0.0_f64;
    let mut hi = f64::INFINITY;
    for _ in 0..30 {
        let p = t_pval(t, nu, log_b);
        let err = p - alpha_two;
        if err > 0.0 {
            lo = t;
        } else {
            hi = t;
        }
        if err.abs() <= 1e-15 {
            break;
        }
        let t2 = t * t;
        let denom = nu + t2;
        let y = t2 / denom;
        let lx = if y < 0.5 { (-y).ln_1p() } else { (nu / denom).ln() };
        let dp = -2.0 * (log_c + 0.5 * (nu + 1.0) * lx).exp();
        let r = err / dp;
        let mut nt = t - r / (1.0 + 0.5 * r * (nu + 1.0) * t / denom);
        if nt <= lo || nt >= hi {
            nt = if hi.is_finite() { 0.5 * (lo + hi) } else { t * 2.0 };
        }
        if (nt - t).abs() <= 1e-14 * (1.0 + t.abs()) {
            return nt;
        }
        t = nt;
    }
    t
}

#[inline]
fn clean_zero(v: f64) -> f64 {
    if v.abs() < 5e-13 { 0.0 } else { v }
}

fn stream_welford(sc: &mut Scanner, n: usize) -> (f64, f64) {
    let mut mean = sc.next_f64();
    let mut m2 = 0.0_f64;
    for k in 2..=n {
        let x = sc.next_f64();
        let delta = x - mean;
        mean += delta / (k as f64);
        m2 += delta * (x - mean);
    }
    (mean, m2)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n1 = match sc.next_token() {
        Some(tok) => tok.parse::<usize>().unwrap(),
        None => return,
    };
    let n2 = sc.next_usize();
    let alpha = sc.next_f64();
    let delta_l = sc.next_f64();
    let delta_u = sc.next_f64();

    let (mx, ss1) = stream_welford(&mut sc, n1);
    let (my, ss2) = stream_welford(&mut sc, n2);
    let d = mx - my;

    let df1 = (n1 - 1) as f64;
    let df2 = (n2 - 1) as f64;
    let v1 = ss1 / (df1 * n1 as f64);
    let v2 = ss2 / (df2 * n2 as f64);
    let vsum = v1 + v2;
    let se_w = vsum.sqrt();
    let nu_w = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2);

    let a = 0.5 * nu_w;
    let log_b = lgamma(a) + LOG_SQRT_PI - lgamma(a + 0.5);

    let t_nhst = d / se_w;
    let p_nhst = t_pval(t_nhst, nu_w, log_b);

    let t_l = (d - delta_l) / se_w;
    let pl_two = t_pval(t_l, nu_w, log_b);
    let p_l = if t_l >= 0.0 {
        0.5 * pl_two
    } else {
        1.0 - 0.5 * pl_two
    };

    let t_u = (d - delta_u) / se_w;
    let pu_two = t_pval(t_u, nu_w, log_b);
    let p_u = if t_u <= 0.0 {
        0.5 * pu_two
    } else {
        1.0 - 0.5 * pu_two
    };

    let p_tost = p_l.max(p_u);

    let t_star = t_crit_halley(2.0 * alpha, nu_w, log_b);
    let hw = t_star * se_w;
    let ci_l = d - hw;
    let ci_u = d + hw;

    let diff = p_nhst < alpha;
    let equiv = p_tost < alpha;
    let cls = match (equiv, diff) {
        (true, true) => "EQUIVALENT_AND_DIFF",
        (true, false) => "EQUIVALENT_ONLY",
        (false, true) => "DIFFERENT_ONLY",
        (false, false) => "INCONCLUSIVE",
    };

    let mut out = String::with_capacity(160);
    writeln!(out, "{:.6} {:.6}", clean_zero(t_nhst), p_nhst).unwrap();
    writeln!(
        out,
        "{:.6} {:.6} {:.6} {:.6} {:.6}",
        clean_zero(t_l),
        p_l,
        clean_zero(t_u),
        p_u,
        p_tost
    )
    .unwrap();
    writeln!(out, "{:.6} {:.6}", clean_zero(ci_l), clean_zero(ci_u)).unwrap();
    writeln!(out, "{}", cls).unwrap();
    print!("{}", out);
}
