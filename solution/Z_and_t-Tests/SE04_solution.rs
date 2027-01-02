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
fn read_mean_ss(sc: &mut Scanner<'_>, n: usize) -> (f64, f64) {
    let x0 = sc.next_f64();
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    for _ in 1..n {
        let u = sc.next_f64() - x0;
        s1 += u;
        s2 += u * u;
    }
    let mean_u = s1 / (n as f64);
    (x0 + mean_u, s2 - s1 * mean_u)
}

fn main() {
    let mut buf = Vec::with_capacity(262_144);
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner::new(&buf);

    let n1 = sc.next_usize();
    let n2 = sc.next_usize();

    let (m1, ss1) = read_mean_ss(&mut sc, n1);
    let (m2, ss2) = read_mean_ss(&mut sc, n2);

    let df1 = (n1 - 1) as f64;
    let df2 = (n2 - 1) as f64;
    let df_pool = n1 + n2 - 2;

    let s1_sq = ss1 / df1;
    let s2_sq = ss2 / df2;
    let sp_sq = (ss1 + ss2) / (df_pool as f64);

    let diff = m1 - m2;
    let mut t_pool = diff / (sp_sq * (1.0 / (n1 as f64) + 1.0 / (n2 as f64))).sqrt();

    let v1 = s1_sq / (n1 as f64);
    let v2 = s2_sq / (n2 as f64);
    let vsum = v1 + v2;
    let mut t_welch = diff / vsum.sqrt();
    let nu = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2);

    let mut t_diff = (t_pool - t_welch).abs();
    let mut df_loss = (df_pool as f64 - nu).max(0.0);

    if t_pool == 0.0 {
        t_pool = 0.0;
    }
    if t_welch == 0.0 {
        t_welch = 0.0;
    }
    if t_diff == 0.0 {
        t_diff = 0.0;
    }
    if df_loss == 0.0 {
        df_loss = 0.0;
    }

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(
        out,
        "{:.4} {}\n{:.4} {:.4}\n{:.4} {:.4}",
        t_pool, df_pool, t_welch, nu, t_diff, df_loss
    )
    .unwrap();
}
