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

fn read_arm(sc: &mut Scanner<'_>, c: usize, ssw: &mut f64) -> (usize, u64, f64, Vec<usize>, Vec<f64>) {
    let mut n_arm = 0usize;
    let mut sum_m2 = 0u64;
    let mut s_arm = 0.0_f64;
    let mut ms = Vec::with_capacity(c);
    let mut means = Vec::with_capacity(c);
    for _ in 0..c {
        let mg = sc.next_usize();
        let x0 = sc.next_f64();
        let mut s1 = 0.0_f64;
        let mut s2 = 0.0_f64;
        for _ in 1..mg {
            let u = sc.next_f64() - x0;
            s1 += u;
            s2 += u * u;
        }
        let mgf = mg as f64;
        let ub = s1 / mgf;
        let yg = x0 + ub;
        *ssw += s2 - s1 * ub;
        n_arm += mg;
        sum_m2 += (mg as u64) * (mg as u64);
        s_arm += mgf * yg;
        ms.push(mg);
        means.push(yg);
    }
    (n_arm, sum_m2, s_arm, ms, means)
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let c1 = sc.next_usize();
    let c2 = sc.next_usize();
    let alpha = sc.next_f64();

    let mut ssw = 0.0_f64;
    let (n1, sum_m2_1, s1, m1, mean1) = read_arm(&mut sc, c1, &mut ssw);
    let (n2, sum_m2_2, s2, m2, mean2) = read_arm(&mut sc, c2, &mut ssw);

    let g = (c1 + c2) as f64;
    let n1f = n1 as f64;
    let n2f = n2 as f64;
    let nf = n1f + n2f;
    let ybar1 = s1 / n1f;
    let ybar2 = s2 / n2f;

    let mut ssb = 0.0_f64;
    for i in 0..c1 {
        let d = mean1[i] - ybar1;
        ssb += (m1[i] as f64) * d * d;
    }
    for i in 0..c2 {
        let d = mean2[i] - ybar2;
        ssb += (m2[i] as f64) * d * d;
    }

    // Naive pooled Student-t via exact ANOVA decomposition (SS_within_arms = SSW + SSB)
    let sp2_naive = (ssw + ssb) / (nf - 2.0);
    let t_naive = (ybar1 - ybar2) / (sp2_naive * (1.0 / n1f + 1.0 / n2f)).sqrt();
    let p_naive = t_pval_sq(t_naive * t_naive, nf - 2.0);

    // ICC, Kish DEFF, N_eff
    let msb = ssb / (g - 2.0);
    let msw = ssw / (nf - g);
    let m0 = (nf - (sum_m2_1 as f64) / n1f - (sum_m2_2 as f64) / n2f) / (g - 2.0);
    let sig_b2 = if msb > msw { (msb - msw) / m0 } else { 0.0 };
    let icc = sig_b2 / (sig_b2 + msw);
    let deff = 1.0 + (m0 - 1.0) * icc;
    let n_eff = nf / deff;

    // Cluster-summary Welch t-test
    let c1f = c1 as f64;
    let c2f = c2 as f64;
    let mu1 = mean1.iter().sum::<f64>() / c1f;
    let mu2 = mean2.iter().sum::<f64>() / c2f;
    let v1 = mean1.iter().map(|&v| { let d = v - mu1; d * d }).sum::<f64>() / (c1f - 1.0);
    let v2 = mean2.iter().map(|&v| { let d = v - mu2; d * d }).sum::<f64>() / (c2f - 1.0);
    let a1 = v1 / c1f;
    let a2 = v2 / c2f;
    let se2 = a1 + a2;
    let t_clust = (mu1 - mu2) / se2.sqrt();
    let df_clust = (se2 * se2) / (a1 * a1 / (c1f - 1.0) + a2 * a2 / (c2f - 1.0));
    let p_clust = t_pval_sq(t_clust * t_clust, df_clust);

    let rn = p_naive < alpha;
    let rc = p_clust < alpha;
    let status = match (rn, rc) {
        (true, false) => "PSEUDOREPLICATION_TRAP",
        (true, true) => "BOTH_REJECT",
        (false, true) => "CLUSTER_ONLY",
        (false, false) => "NEITHER",
    };

    let out = format!(
        "{:.6} {:.6} {:.6} {:.6} {:.6}\n{:.6} {:.6} {:.6} {}\n",
        zfix(t_naive),
        zfix(p_naive),
        zfix(icc),
        zfix(deff),
        zfix(n_eff),
        zfix(t_clust),
        zfix(df_clust),
        zfix(p_clust),
        status
    );
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
