use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

const LOG_SQRT_PI: f64 = 0.5723649429247001;
const Z95: f64 = 1.959963984540054;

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
    if x <= 0.0 {
        return 0.0;
    }
    if y <= 0.0 {
        return 1.0;
    }
    let lx = if y < 0.5 { (-y).ln_1p() } else { x.ln() };
    let ly = if x < 0.5 { (-x).ln_1p() } else { y.ln() };
    let bt = (a * lx + 0.5 * ly - log_b).exp();
    if x < (a + 1.0) / (a + 2.5) {
        bt * betacf(a, 0.5, x) / a
    } else {
        1.0 - bt * betacf(0.5, a, y) * 2.0
    }
}

fn t_crit_95(nu: f64, log_b: f64) -> f64 {
    let alpha = 0.05_f64;
    let mut t = if nu < 3.0 {
        let mut x0 = (0.5 * alpha * nu * log_b.exp()).powf(2.0 / nu);
        x0 = x0.clamp(1e-12, 0.9999);
        (nu * (1.0 - x0) / x0).sqrt()
    } else {
        let z = Z95;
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

    let log_pdf_c = -log_b - 0.5 * nu.ln();
    let mut lo = 0.0_f64;
    let mut hi = f64::INFINITY;
    for _ in 0..30 {
        let p = t_pval(t, nu, log_b);
        let err = p - alpha;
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
        let dp = -2.0 * (log_pdf_c + 0.5 * (nu + 1.0) * lx).exp();
        let r = err / dp;
        let step = r / (1.0 + 0.5 * r * (nu + 1.0) * t / denom);
        let mut nt = t - step;
        if nt <= lo || nt >= hi {
            nt = if hi.is_finite() { 0.5 * (lo + hi) } else { t * 2.0 };
        }
        if (nt - t).abs() <= 1e-14 * (1.0 + t.abs()) {
            t = nt;
            break;
        }
        t = nt;
    }
    t
}

#[inline]
fn clean_zero(v: f64) -> f64 {
    if v.abs() < 5e-13 { 0.0 } else { v }
}

fn mean_ssd(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let mut sum = 0.0;
    for &x in xs {
        sum += x;
    }
    let m = sum / n;
    let mut ssd = 0.0;
    for &x in xs {
        let d = x - m;
        ssd += d * d;
    }
    (m, ssd)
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

    let mut xs = Vec::with_capacity(n1);
    for _ in 0..n1 {
        xs.push(sc.next_f64());
    }
    let mut ys = Vec::with_capacity(n2);
    for _ in 0..n2 {
        ys.push(sc.next_f64());
    }

    let (mx, ss1) = mean_ssd(&xs);
    let (my, ss2) = mean_ssd(&ys);
    let d = mx - my;

    let fn1 = n1 as f64;
    let fn2 = n2 as f64;
    let df1 = (n1 - 1) as f64;
    let df2 = (n2 - 1) as f64;

    let nu_p = (n1 + n2 - 2) as f64;
    let sp2 = (ss1 + ss2) / nu_p;
    let se_p = (sp2 * (1.0 / fn1 + 1.0 / fn2)).sqrt();
    let t_p = d / se_p;
    let ap = 0.5 * nu_p;
    let log_bp = lgamma(ap) + LOG_SQRT_PI - lgamma(ap + 0.5);
    let p_p = t_pval(t_p, nu_p, log_bp);

    let v1 = ss1 / (df1 * fn1);
    let v2 = ss2 / (df2 * fn2);
    let vsum = v1 + v2;
    let se_w = vsum.sqrt();
    let t_w = d / se_w;
    let nu_w = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2);
    let aw = 0.5 * nu_w;
    let log_bw = lgamma(aw) + LOG_SQRT_PI - lgamma(aw + 0.5);
    let p_w = t_pval(t_w, nu_w, log_bw);

    let t_star = t_crit_95(nu_w, log_bw);
    let hw = t_star * se_w;
    let ci_lo = d - hw;
    let ci_hi = d + hw;

    let rp = p_p < alpha;
    let rw = p_w < alpha;
    let cls = match (rp, rw) {
        (true, true) => "BOTH_REJECT",
        (true, false) => "POOLED_ONLY",
        (false, true) => "WELCH_ONLY",
        (false, false) => "BOTH_FAIL",
    };

    let mut out = String::with_capacity(128);
    writeln!(out, "{:.6} {:.6}", clean_zero(t_p), p_p).unwrap();
    writeln!(out, "{:.6} {:.6} {:.6}", clean_zero(t_w), nu_w, p_w).unwrap();
    writeln!(out, "{:.6} {:.6}", clean_zero(ci_lo), clean_zero(ci_hi)).unwrap();
    writeln!(out, "{}", cls).unwrap();
    print!("{}", out);
}
