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

fn main() {
    let mut buf = Vec::with_capacity(262_144);
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let mode = sc.next_token();
    let is_known = mode[0] == b'K';
    let n = sc.next_usize();
    let (mut center, mut scale) = if is_known {
        (sc.next_f64(), sc.next_f64())
    } else {
        (0.0, 0.0)
    };

    let mut xs = Vec::with_capacity(n);
    for _ in 0..n {
        xs.push(sc.next_f64());
    }

    if !is_known {
        let x0 = xs[0];
        let mut s1 = 0.0_f64;
        for &x in &xs {
            s1 += x - x0;
        }
        center = x0 + s1 / (n as f64);
        let mut ss = 0.0_f64;
        for &x in &xs {
            let d = x - center;
            ss += d * d;
        }
        scale = (ss / ((n - 1) as f64)).sqrt();
    }

    let s1_lim = scale;
    let s2_lim = 2.0 * scale;
    let s3_lim = 3.0 * scale;

    let mut c1 = 0usize;
    let mut c2 = 0usize;
    let mut c3 = 0usize;
    let mut cout = 0usize;
    let mut max_ad = -1.0_f64;
    let mut idx_max = 0usize;

    for (i, &x) in xs.iter().enumerate() {
        let ad = (x - center).abs();
        if ad <= s1_lim {
            c1 += 1;
        } else if ad <= s2_lim {
            c2 += 1;
        } else if ad <= s3_lim {
            c3 += 1;
        } else {
            cout += 1;
        }
        if ad > max_ad {
            max_ad = ad;
            idx_max = i;
        }
    }

    let mut z_max = (xs[idx_max] - center) / scale;
    if center == 0.0 {
        center = 0.0;
    }
    if z_max == 0.0 {
        z_max = 0.0;
    }

    let inv_n = 100.0 / (n as f64);
    let c12 = c1 + c2;
    let c123 = c12 + c3;

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(
        out,
        "{:.4} {:.4}\n{} {} {} {}\n{} {:.4}\n{:.4} {:.4} {:.4}",
        center,
        scale,
        c1,
        c2,
        c3,
        cout,
        idx_max,
        z_max,
        (c1 as f64) * inv_n,
        (c12 as f64) * inv_n,
        (c123 as f64) * inv_n
    )
    .unwrap();
}
