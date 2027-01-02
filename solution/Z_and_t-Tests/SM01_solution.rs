use std::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI};
use std::io::{self, Read, Write};

const INV_SQRT_2PI: f64 = 0.3989422804014327;
const POW10: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11,
    1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline(always)]
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline(always)]
    fn skip_ws(&mut self) {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn next_token(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.pos;
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] > b' ' {
            self.pos += 1;
        }
        &self.bytes[start..self.pos]
    }

    #[inline(always)]
    fn next_usize(&mut self) -> usize {
        self.skip_ws();
        let len = self.bytes.len();
        let mut val = 0usize;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        val
    }

    #[inline(always)]
    fn next_f64(&mut self) -> f64 {
        let tok = self.next_token();
        let mut i = 0;
        let len = tok.len();
        let mut neg = false;
        if i < len && tok[i] == b'-' {
            neg = true;
            i += 1;
        } else if i < len && tok[i] == b'+' {
            i += 1;
        }
        let mut mant = 0u64;
        let mut digits = 0u32;
        let mut frac = 0usize;
        let mut in_frac = false;
        let mut simple = true;
        while i < len {
            let b = tok[i];
            if b.is_ascii_digit() {
                if digits < 15 {
                    mant = mant * 10 + (b - b'0') as u64;
                    digits += 1;
                    if in_frac {
                        frac += 1;
                    }
                } else {
                    simple = false;
                    break;
                }
            } else if b == b'.' && !in_frac {
                in_frac = true;
            } else {
                simple = false;
                break;
            }
            i += 1;
        }
        if simple && digits > 0 && frac <= 22 {
            let v = if frac == 0 {
                mant as f64
            } else {
                (mant as f64) / POW10[frac]
            };
            if neg { -v } else { v }
        } else {
            std::str::from_utf8(tok).unwrap().parse::<f64>().unwrap()
        }
    }
}

#[inline(always)]
fn erfc_nonneg(x: f64) -> f64 {
    if x < 1.8 {
        let x2 = x * x;
        let two_x2 = 2.0 * x2;
        let mut term = x;
        let mut sum = x;
        let mut denom = 1.0;
        for _ in 0..64 {
            denom += 2.0;
            term *= two_x2 / denom;
            sum += term;
            if term <= sum * 1e-16 {
                break;
            }
        }
        let erf_val = FRAC_2_SQRT_PI * (-x2).exp() * sum;
        (1.0 - erf_val).max(0.0)
    } else if x > 27.5 {
        0.0
    } else {
        let x2 = x * x;
        let mut b = x2 + 0.5;
        let mut c = 1e30_f64;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..=100 {
            let fi = i as f64;
            let an = -fi * (fi - 0.5);
            b += 2.0;
            d = an * d + b;
            if d.abs() < 1e-30 {
                d = 1e-30;
            }
            c = b + an / c;
            if c.abs() < 1e-30 {
                c = 1e-30;
            }
            d = 1.0 / d;
            let del = d * c;
            h *= del;
            if (del - 1.0).abs() <= 1e-16 {
                break;
            }
        }
        (0.5 * FRAC_2_SQRT_PI) * x * (-x2).exp() * h
    }
}

#[inline(always)]
fn erfc(x: f64) -> f64 {
    if x >= 0.0 {
        erfc_nonneg(x)
    } else {
        2.0 - erfc_nonneg(-x)
    }
}

#[inline(always)]
fn norm_ppf(p: f64) -> f64 {
    let q = p - 0.5;
    if q.abs() <= 0.425 {
        let r = 0.180625 - q * q;
        let num = (((((((2.5090809287301226727e3 * r + 3.3430575583588128105e4) * r
            + 6.7265770927008700853e4)
            * r
            + 4.5921953931549871457e4)
            * r
            + 1.3731693765509461125e4)
            * r
            + 1.9715909503065514427e3)
            * r
            + 1.3314166789178437745e2)
            * r
            + 3.3871328727963666080)
            * q;
        let den = ((((((5.2264952788528545610e3 * r + 2.8729085735721942674e4) * r
            + 3.9307895800092710610e4)
            * r
            + 2.1213794301586595867e4)
            * r
            + 5.3941960214247511077e3)
            * r
            + 6.8718700749205790830e2)
            * r
            + 4.2313330701600911252e1)
            * r
            + 1.0;
        return num / den;
    }
    let mut r = if q <= 0.0 { p } else { 1.0 - p };
    r = (-r.ln()).sqrt();
    let (num, den) = if r <= 5.0 {
        r -= 1.6;
        let num = ((((((7.74545014278341407640e-4 * r + 2.27238449892691845833e-2) * r
            + 2.41780725177450611770e-1)
            * r
            + 1.27045825245236838258)
            * r
            + 3.64784832476320460504)
            * r
            + 5.76949722146069140550)
            * r
            + 4.63033784615654529590)
            * r
            + 1.42343711074968357734;
        let den = ((((((1.05075007164441684324e-9 * r + 5.47593808499534494600e-4) * r
            + 1.51986665636164571966e-2)
            * r
            + 1.48103976427480074590e-1)
            * r
            + 6.89767334985100004550e-1)
            * r
            + 1.67638483018380384940)
            * r
            + 2.05319162663775882187)
            * r
            + 1.0;
        (num, den)
    } else {
        r -= 5.0;
        let num = ((((((2.01033439929228813265e-7 * r + 2.71155556874348757815e-5) * r
            + 1.24266094738807843860e-3)
            * r
            + 2.65321895265761230930e-2)
            * r
            + 2.96560571828504891230e-1)
            * r
            + 1.78482653991729133580)
            * r
            + 5.46378491116411436990)
            * r
            + 6.65790464350110377720;
        let den = ((((((2.04426310338993978564e-15 * r + 1.42151175831644588870e-7) * r
            + 1.84631831751005468180e-5)
            * r
            + 7.86869131145613259100e-4)
            * r
            + 1.48753612908506148525e-2)
            * r
            + 1.36929880922735805310e-1)
            * r
            + 5.99832206555887937690e-1)
            * r
            + 1.0;
        (num, den)
    };
    let x = num / den;
    if q < 0.0 { -x } else { x }
}

#[inline(always)]
fn power_from_lam(lam: f64, zc: f64) -> f64 {
    if zc + lam < 8.5 {
        0.5 * (erfc((zc - lam) * FRAC_1_SQRT_2) + erfc_nonneg((zc + lam) * FRAC_1_SQRT_2))
    } else {
        0.5 * erfc((zc - lam) * FRAC_1_SQRT_2)
    }
}

fn main() {
    let mut buf = Vec::with_capacity(65_536);
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let q = sc.next_usize();
    let stdout = io::stdout();
    let mut out = io::BufWriter::with_capacity(65_536, stdout.lock());

    for _ in 0..q {
        let delta = sc.next_f64();
        let s1 = sc.next_f64();
        let s2 = sc.next_f64();
        let alpha = sc.next_f64();
        let pt = sc.next_f64();
        let r = sc.next_f64();
        let n1_pil = sc.next_usize();

        let zc = norm_ppf(1.0 - 0.5 * alpha);
        let zb = norm_ppf(pt);

        let mut lam_t = zc + zb;
        if lam_t + zc < 8.5 {
            for _ in 0..3 {
                let f = power_from_lam(lam_t, zc) - pt;
                if f.abs() < 1e-15 {
                    break;
                }
                let a = lam_t - zc;
                let b = lam_t + zc;
                let df = INV_SQRT_2PI * ((-0.5 * a * a).exp() - (-0.5 * b * b).exp());
                lam_t -= f / df;
            }
        }

        let s1_sq = s1 * s1;
        let s2_sq = s2 * s2;

        let n2_pil = (r * (n1_pil as f64)).ceil() as usize;
        let lam_pil = delta / (s1_sq / (n1_pil as f64) + s2_sq / (n2_pil as f64)).sqrt();
        let pil_pow = power_from_lam(lam_pil, zc);

        let tvar = (delta / lam_t) * (delta / lam_t);
        let n_hi = (((s1_sq + s2_sq / r) / tvar).ceil() as isize).max(1) as usize;
        let b_coef = tvar - r * s1_sq - s2_sq;
        let disc = (b_coef * b_coef + 4.0 * r * tvar * s1_sq).sqrt();
        let n_lo_f = if b_coef > 0.0 {
            2.0 * s1_sq / (b_coef + disc)
        } else {
            (-b_coef + disc) / (2.0 * r * tvar)
        };
        let n_lo = (n_lo_f as usize).max(1);

        let mut n1 = if n_hi.saturating_sub(n_lo) <= 16 {
            let mut k = n_lo;
            while s1_sq / (k as f64) + s2_sq / (r * (k as f64)).ceil() > tvar {
                k += 1;
            }
            k
        } else {
            let mut lo = n_lo;
            let mut hi = n_hi;
            while lo < hi {
                let mid = lo + ((hi - lo) >> 1);
                if s1_sq / (mid as f64) + s2_sq / (r * (mid as f64)).ceil() <= tvar {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
            lo
        };

        let mut n2 = (r * (n1 as f64)).ceil() as usize;
        let mut ach = power_from_lam(delta / (s1_sq / (n1 as f64) + s2_sq / (n2 as f64)).sqrt(), zc);
        while ach < pt {
            n1 += 1;
            n2 = (r * (n1 as f64)).ceil() as usize;
            ach = power_from_lam(delta / (s1_sq / (n1 as f64) + s2_sq / (n2 as f64)).sqrt(), zc);
        }
        while n1 > 1 {
            let p1 = n1 - 1;
            let p2 = (r * (p1 as f64)).ceil() as usize;
            let pv = s1_sq / (p1 as f64) + s2_sq / (p2 as f64);
            if pv > tvar * 1.000000001 {
                break;
            }
            let pp = power_from_lam(delta / pv.sqrt(), zc);
            if pp >= pt {
                n1 = p1;
                n2 = p2;
                ach = pp;
            } else {
                break;
            }
        }

        writeln!(
            out,
            "{:.6} {:.6} {:.6} {} {} {:.6}",
            zc, zb, pil_pow, n1, n2, ach
        )
        .unwrap();
    }
}
