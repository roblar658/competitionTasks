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
    let is_one = mode[0] == b'O';
    let n = sc.next_usize();
    let (mut mean_w, ss, t_crit) = if is_one {
        let mu0 = sc.next_f64();
        let t_crit = sc.next_f64();
        let mut ws = Vec::with_capacity(n);
        let mut sum_w = 0.0_f64;
        for _ in 0..n {
            let w = sc.next_f64() - mu0;
            sum_w += w;
            ws.push(w);
        }
        let mean_w = sum_w / (n as f64);
        let mut ss = 0.0_f64;
        for &w in &ws {
            let d = w - mean_w;
            ss += d * d;
        }
        (mean_w, ss, t_crit)
    } else {
        let t_crit = sc.next_f64();
        let mut xs = Vec::with_capacity(n);
        for _ in 0..n {
            xs.push(sc.next_f64());
        }
        let mut ws = Vec::with_capacity(n);
        let mut sum_w = 0.0_f64;
        for &x in &xs {
            let w = sc.next_f64() - x;
            sum_w += w;
            ws.push(w);
        }
        let mean_w = sum_w / (n as f64);
        let mut ss = 0.0_f64;
        for &w in &ws {
            let d = w - mean_w;
            ss += d * d;
        }
        (mean_w, ss, t_crit)
    };

    let df = n - 1;
    let s_w = (ss / (df as f64)).sqrt();
    let se = s_w / (n as f64).sqrt();
    let mut t_stat = mean_w / se;
    let mut d = mean_w / s_w;
    let dec = if t_stat.abs() > t_crit { "REJECT" } else { "KEEP" };

    if mean_w == 0.0 {
        mean_w = 0.0;
    }
    if t_stat == 0.0 {
        t_stat = 0.0;
    }
    if d == 0.0 {
        d = 0.0;
    }

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(
        out,
        "{:.4} {:.4} {:.4}\n{:.4} {} {:.4}\n{}",
        mean_w, s_w, se, t_stat, df, d, dec
    )
    .unwrap();
}
