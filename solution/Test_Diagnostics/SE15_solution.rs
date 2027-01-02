use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const INV_SQRT2: f64 = 0.7071067811865475244;
const TWO_OVER_PI: f64 = 2.0 / PI;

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
fn t_pval(df: usize, t: f64, coefs: &[f64; 32], sqrts: &[f64; 32]) -> f64 {
    let t2 = t * t;
    if df >= 25 {
        let dff = df as f64;
        let a = dff - 0.5;
        let b = 48.0 * a * a;
        let z2 = a * (t2 / dff).ln_1p();
        let z = z2.sqrt();
        let y = (((((-0.4 * z2 - 3.3) * z2 - 24.0) * z2 - 85.5)
            / (0.8 * z2 * z2 + 100.0 + b)
            + z2
            + 3.0)
            / b
            + 1.0)
            * z;
        cody_erfc(y * INV_SQRT2)
    } else if df == 1 {
        TWO_OVER_PI * (1.0 / t).atan()
    } else if df == 2 {
        let r = (2.0 + t2).sqrt();
        2.0 / (r * (r + t))
    } else if df == 3 {
        let s3 = sqrts[3];
        let p = TWO_OVER_PI * ((s3 / t).atan() - t * s3 / (3.0 + t2));
        if p > 0.0 { p } else { 0.0 }
    } else if df == 4 {
        let denom = 4.0 + t2;
        let p = 1.0 - (t / denom.sqrt()) * (1.0 + 2.0 / denom);
        if p > 0.0 { p } else { 0.0 }
    } else {
        let dff = df as f64;
        let denom = dff + t2;
        let x = dff / denom;
        let mut s = 1.0;
        let mut k = df - 2;
        if df & 1 == 1 {
            while k >= 3 {
                s = 1.0 + s * coefs[k] * x;
                k -= 2;
            }
            let sdf = sqrts[df];
            let p = TWO_OVER_PI * ((sdf / t).atan() - (t * sdf / denom) * s);
            if p > 0.0 { p } else { 0.0 }
        } else {
            while k >= 2 {
                s = 1.0 + s * coefs[k] * x;
                k -= 2;
            }
            let p = 1.0 - (t / denom.sqrt()) * s;
            if p > 0.0 { p } else { 0.0 }
        }
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let q = sc.next_usize();

    let mut coefs = [0.0f64; 32];
    let mut sqrts = [0.0f64; 32];
    for k in 1..32 {
        coefs[k] = (k - 1) as f64 / (k as f64);
        sqrts[k] = (k as f64).sqrt();
    }

    let mut out = String::with_capacity(q * 32 + 64);
    let mut fp_count = 0usize;
    let mut max_gap = -1.0f64;
    let mut idx_max = 0usize;

    for i in 0..q {
        let t = sc.next_f64().abs();
        let df = sc.next_usize() - 1;
        let alpha = sc.next_f64();

        let (pz, pt) = if t == 0.0 {
            (1.0, 1.0)
        } else {
            (cody_erfc(t * INV_SQRT2), t_pval(df, t, &coefs, &sqrts))
        };

        let status = if pt < alpha {
            "BOTH_REJECT"
        } else if pz < alpha {
            fp_count += 1;
            "FALSE_POS"
        } else {
            "BOTH_KEEP"
        };

        let gap = (pt - pz).abs();
        if gap > max_gap {
            max_gap = gap;
            idx_max = i;
        }

        writeln!(out, "{:.6} {:.6} {}", pz, pt, status).unwrap();
    }

    writeln!(out, "{} {} {:.6}", fp_count, idx_max, max_gap).unwrap();
    io::stdout().write_all(out.as_bytes()).unwrap();
}
