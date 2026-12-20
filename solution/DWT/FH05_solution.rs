use std::fmt::Write;
use std::io::{self, Read};

const ALPHA_16: i64 = -103_949;
const BETA_12: i64 = -217;
const GAMMA_15: i64 = 28_931;
const DELTA_15: i64 = 14_533;
const K_16: i64 = 80_621;
const K_INV_15: i64 = 26_637;

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let levels = sc.next_i64() as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64());
    }

    let mut s = vec![0i64; n >> 1];
    let mut d = vec![0i64; n >> 1];
    let mut m = n;

    for _ in 0..levels {
        let half = m >> 1;
        for i in 0..half {
            s[i] = a[i << 1];
            d[i] = a[(i << 1) | 1];
        }
        // Step 1: predict alpha
        for i in 0..half - 1 {
            d[i] += (ALPHA_16 * (s[i] + s[i + 1]) + 32_768) >> 16;
        }
        d[half - 1] += (ALPHA_16 * s[half - 1] + 16_384) >> 15;

        // Step 2: update beta
        s[0] += (BETA_12 * d[0] + 1_024) >> 11;
        for i in 1..half {
            s[i] += (BETA_12 * (d[i - 1] + d[i]) + 2_048) >> 12;
        }

        // Step 3: predict gamma
        for i in 0..half - 1 {
            d[i] += (GAMMA_15 * (s[i] + s[i + 1]) + 16_384) >> 15;
        }
        d[half - 1] += (GAMMA_15 * s[half - 1] + 8_192) >> 14;

        // Step 4: update delta
        s[0] += (DELTA_15 * d[0] + 8_192) >> 14;
        for i in 1..half {
            s[i] += (DELTA_15 * (d[i - 1] + d[i]) + 16_384) >> 15;
        }

        // Step 5: scaling
        for i in 0..half {
            a[i] = (K_INV_15 * s[i] + 16_384) >> 15;
            a[half + i] = (K_16 * d[i] + 32_768) >> 16;
        }
        m = half;
    }

    let mut out = String::with_capacity(n * 8);
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", v).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
