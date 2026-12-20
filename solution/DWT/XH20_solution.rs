use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const ALPHA: i128 = -103_949;
const BETA: i128 = -3_472;
const GAMMA: i128 = 57_862;
const DELTA: i128 = 29_066;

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
    fn next_is_fwd(&mut self) -> bool {
        self.skip_ws();
        let is_fwd = self.buf[self.pos] == b'F';
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        is_fwd
    }

    #[inline]
    fn next_i128(&mut self) -> i128 {
        self.skip_ws();
        let len = self.buf.len();
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i128;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i128;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

#[inline]
fn fp(v: i128) -> i128 {
    (v + 32_768) >> 16
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }

    let mut sc = Scanner::new(&input);
    let is_fwd = sc.next_is_fwd();
    let n = sc.next_i128() as usize;
    let levels = sc.next_i128() as usize;

    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i128());
    }

    let mut s = vec![0i128; n >> 1];
    let mut d = vec![0i128; n >> 1];

    if is_fwd {
        let mut m = n;
        for _ in 0..levels {
            let half = m >> 1;
            let hm1 = half - 1;
            for i in 0..half {
                s[i] = a[i << 1];
                d[i] = a[(i << 1) | 1];
            }

            for i in 0..hm1 {
                d[i] += fp(ALPHA * (s[i] + s[i + 1]));
            }
            d[hm1] += fp(ALPHA * (s[hm1] << 1));

            s[0] += fp(BETA * (d[0] << 1));
            for i in 1..half {
                s[i] += fp(BETA * (d[i - 1] + d[i]));
            }

            for i in 0..hm1 {
                d[i] += fp(GAMMA * (s[i] + s[i + 1]));
            }
            d[hm1] += fp(GAMMA * (s[hm1] << 1));

            s[0] += fp(DELTA * (d[0] << 1));
            for i in 1..half {
                s[i] += fp(DELTA * (d[i - 1] + d[i]));
            }

            a[..half].copy_from_slice(&s[..half]);
            a[half..m].copy_from_slice(&d[..half]);
            m = half;
        }
    } else {
        for lvl in (0..levels).rev() {
            let m = n >> lvl;
            let half = m >> 1;
            let hm1 = half - 1;
            s[..half].copy_from_slice(&a[..half]);
            d[..half].copy_from_slice(&a[half..m]);

            s[0] -= fp(DELTA * (d[0] << 1));
            for i in 1..half {
                s[i] -= fp(DELTA * (d[i - 1] + d[i]));
            }

            for i in 0..hm1 {
                d[i] -= fp(GAMMA * (s[i] + s[i + 1]));
            }
            d[hm1] -= fp(GAMMA * (s[hm1] << 1));

            s[0] -= fp(BETA * (d[0] << 1));
            for i in 1..half {
                s[i] -= fp(BETA * (d[i - 1] + d[i]));
            }

            for i in 0..hm1 {
                d[i] -= fp(ALPHA * (s[i] + s[i + 1]));
            }
            d[hm1] -= fp(ALPHA * (s[hm1] << 1));

            for i in 0..half {
                a[i << 1] = s[i];
                a[(i << 1) | 1] = d[i];
            }
        }
    }

    let mut out = String::with_capacity(n * 8);
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
