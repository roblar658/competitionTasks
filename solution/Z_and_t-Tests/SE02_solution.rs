use std::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI};
use std::io::{self, Read, Write};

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

fn main() {
    let mut buf = Vec::with_capacity(262_144);
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let q = sc.next_usize();
    let stdout = io::stdout();
    let mut out = io::BufWriter::with_capacity(262_144, stdout.lock());
    let mut rej = 0usize;

    for _ in 0..q {
        let xbar = sc.next_f64();
        let mu0 = sc.next_f64();
        let sigma = sc.next_f64();
        let n = sc.next_usize() as f64;
        let alpha = sc.next_f64();
        let tail = sc.next_token();

        let mut z = (xbar - mu0) * n.sqrt() / sigma;
        let p2 = erfc_nonneg(z.abs() * FRAC_1_SQRT_2);
        let t = 0.5 * p2;
        let phi = if z >= 0.0 { 1.0 - t } else { t };
        let p = match tail[0] {
            b'T' => p2,
            b'L' => phi,
            _ => {
                if z >= 0.0 {
                    t
                } else {
                    1.0 - t
                }
            }
        };
        if z == 0.0 {
            z = 0.0;
        }
        if p < alpha {
            rej += 1;
            writeln!(out, "{:.6} {:.6} {:.6} REJECT", z, phi, p).unwrap();
        } else {
            writeln!(out, "{:.6} {:.6} {:.6} KEEP", z, phi, p).unwrap();
        }
    }

    writeln!(out, "{} {}", rej, q - rej).unwrap();
}
