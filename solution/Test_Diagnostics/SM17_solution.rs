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
    fn next_f64(&mut self) -> f64 {
        self.skip_ws();
        let start = self.pos;
        let b = self.bytes;
        while self.pos < b.len() && b[self.pos] > b' ' {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&b[start..self.pos]).unwrap();
        s.parse::<f64>().unwrap()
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

    let n = sc.next_usize();
    let mu0 = sc.next_f64();
    let alpha = sc.next_f64();

    // Zero-allocation single-pass streaming shifted by x0
    let x0 = sc.next_f64();
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    let mut sp = 0.0_f64;
    let mut prev = 0.0_f64;
    for _ in 1..n {
        let u = sc.next_f64() - x0;
        s1 += u;
        s2 += u * u;
        sp += prev * u;
        prev = u;
    }

    let nf = n as f64;
    let ub = s1 / nf;
    let xb = x0 + ub;
    let ss = s2 - s1 * ub;
    let cov1 = sp - (nf + 1.0) * ub * ub + ub * prev;

    let var = ss / (nf - 1.0);
    let t_naive = (xb - mu0) / (var / nf).sqrt();
    let p_naive = t_pval_sq(t_naive * t_naive, nf - 1.0);

    let rho1 = cov1 / ss;
    let vif = if rho1.abs() < 1e-15 {
        1.0
    } else {
        let omr = 1.0 - rho1;
        let rho_n = rho1.powi(n as i32);
        (1.0 + rho1) / omr - (2.0 * rho1 * (1.0 - rho_n)) / (nf * omr * omr)
    };
    let n_eff = nf / vif;
    let t_corr = t_naive / vif.sqrt();
    let df_corr = (n_eff - 1.0).max(1.0);
    let p_corr = t_pval_sq(t_corr * t_corr, df_corr);

    let rn = p_naive < alpha;
    let rc = p_corr < alpha;
    let verdict = match (rn, rc) {
        (true, false) => "FALSE_ALARM",
        (false, true) => "MISSED_EFFECT",
        (true, true) => "BOTH_REJECT",
        (false, false) => "BOTH_ACCEPT",
    };

    let out = format!(
        "{:.6} {:.6} {:.6}\n{:.6} {:.6}\n{:.6} {:.6}\n{}\n",
        zfix(rho1),
        zfix(vif),
        zfix(n_eff),
        zfix(t_naive),
        zfix(p_naive),
        zfix(t_corr),
        zfix(p_corr),
        verdict
    );
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
