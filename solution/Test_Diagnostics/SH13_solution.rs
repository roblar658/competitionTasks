use std::f64::consts::{FRAC_1_SQRT_2, PI};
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
fn t_pval_sq_lb(t2: f64, df: f64, lb: f64) -> f64 {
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
    let bt = (lb + a * lx + b * ly).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(b, a, y) / b).clamp(0.0, 1.0)
    }
}

#[inline]
fn t_pval_sq(t2: f64, df: f64) -> f64 {
    let a = 0.5 * df;
    let lb = ln_gamma(a + 0.5) - ln_gamma(a) - HALF_LOG_PI;
    t_pval_sq_lb(t2, df, lb)
}

#[inline]
fn group_sorted_stats(v: &mut [f64]) -> (f64, f64, f64, f64) {
    v.sort_unstable_by(f64::total_cmp);
    let n = v.len();
    let nf = n as f64;
    let h = n >> 1;
    let med = if n & 1 == 1 {
        v[h]
    } else {
        0.5 * (v[h - 1] + v[h])
    };
    let mut su = 0.0_f64;
    let mut su2 = 0.0_f64;
    let mut lo = 0.0_f64;
    for &x in &v[..h] {
        lo += x;
        let u = x - med;
        su += u;
        su2 += u * u;
    }
    let mut hi = 0.0_f64;
    for &x in &v[n - h..] {
        hi += x;
        let u = x - med;
        su += u;
        su2 += u * u;
    }
    let dm = su / nf;
    let mean = med + dm;
    let ss = su2 - su * dm;
    let sd = hi - lo;
    let md = sd / nf;
    let ssd = (su2 - sd * md).max(0.0);
    (mean, ss, md, ssd)
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let k = sc.next_usize();
    let alpha = sc.next_f64();
    let alpha_lev = sc.next_f64();

    // Normal lower bound z_lev^2 for F(1, df_pool)
    let mut zlo = 0.0_f64;
    let mut zhi = 10.0_f64;
    for _ in 0..55 {
        let mid = 0.5 * (zlo + zhi);
        let z = mid * FRAC_1_SQRT_2;
        if gammaq_half(z * z) > alpha_lev {
            zlo = mid;
        } else {
            zhi = mid;
        }
    }
    let z_lev = 0.5 * (zlo + zhi);
    let z_lev2 = z_lev * z_lev;

    let mut lb_cache = [f64::NAN; 405];
    let mut x = Vec::with_capacity(200);
    let mut y = Vec::with_capacity(200);

    let mut rej_a: u32 = 0;
    let mut rej_b: u32 = 0;
    let mut rej_c: u32 = 0;
    let mut switched: u32 = 0;
    let mut dis_ab: u32 = 0;
    let mut dis_bc: u32 = 0;
    let mut dis_ac: u32 = 0;
    let mut sum_pa = 0.0_f64;
    let mut sum_pb = 0.0_f64;
    let mut sum_pc = 0.0_f64;
    let mut max_diff_bc = 0.0_f64;

    for _ in 0..k {
        let n1 = sc.next_usize();
        let n2 = sc.next_usize();
        x.clear();
        for _ in 0..n1 {
            x.push(sc.next_f64());
        }
        y.clear();
        for _ in 0..n2 {
            y.push(sc.next_f64());
        }

        let (mean1, ss1, md1, ssd1) = group_sorted_stats(&mut x);
        let (mean2, ss2, md2, ssd2) = group_sorted_stats(&mut y);

        let n1f = n1 as f64;
        let n2f = n2 as f64;
        let df_pool = n1 + n2 - 2;
        let df_pool_f = df_pool as f64;
        let lb = if df_pool < lb_cache.len() {
            if lb_cache[df_pool].is_nan() {
                let a = 0.5 * df_pool_f;
                lb_cache[df_pool] = ln_gamma(a + 0.5) - ln_gamma(a) - HALF_LOG_PI;
            }
            lb_cache[df_pool]
        } else {
            let a = 0.5 * df_pool_f;
            ln_gamma(a + 0.5) - ln_gamma(a) - HALF_LOG_PI
        };

        let diff = mean1 - mean2;
        let diff2 = diff * diff;

        let sp2 = (ss1 + ss2) / df_pool_f;
        let ta2 = diff2 / (sp2 * (1.0 / n1f + 1.0 / n2f));
        let pa = t_pval_sq_lb(ta2, df_pool_f, lb);

        let a1 = ss1 / (n1f * (n1f - 1.0));
        let a2 = ss2 / (n2f * (n2f - 1.0));
        let se2c = a1 + a2;
        let dfc = (se2c * se2c) / (a1 * a1 / (n1f - 1.0) + a2 * a2 / (n2f - 1.0));
        let pc = t_pval_sq(diff2 / se2c, dfc);

        let den_bf = ssd1 + ssd2;
        let sw = if den_bf <= 0.0 {
            md1 != md2
        } else {
            let dmd = md1 - md2;
            let f_bf = (n1f * n2f * df_pool_f * dmd * dmd) / ((n1f + n2f) * den_bf);
            if f_bf <= z_lev2 {
                false
            } else {
                t_pval_sq_lb(f_bf, df_pool_f, lb) < alpha_lev
            }
        };

        let pb = if sw {
            switched += 1;
            pc
        } else {
            pa
        };

        let ra = pa < alpha;
        let rb = pb < alpha;
        let rc = pc < alpha;
        rej_a += ra as u32;
        rej_b += rb as u32;
        rej_c += rc as u32;
        dis_ab += (ra != rb) as u32;
        dis_bc += (rb != rc) as u32;
        dis_ac += (ra != rc) as u32;
        sum_pa += pa;
        sum_pb += pb;
        sum_pc += pc;
        let dbc = (pb - pc).abs();
        if dbc > max_diff_bc {
            max_diff_bc = dbc;
        }
    }

    let inv_k = 1.0 / (k as f64);
    let out = format!(
        "{} {} {} {} {} {} {}\n{:.6} {:.6} {:.6} {:.6}\n",
        rej_a,
        rej_b,
        rej_c,
        switched,
        dis_ab,
        dis_bc,
        dis_ac,
        sum_pa * inv_k,
        sum_pb * inv_k,
        sum_pc * inv_k,
        max_diff_bc
    );
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
