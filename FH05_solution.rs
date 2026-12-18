use std::io::{self, Read, Write};

const ALPHA_16: i64 = -103_949;
const BETA_16: i64 = -3_472;
const GAMMA_16: i64 = 57_862;
const DELTA_16: i64 = 29_066;
const K_16: i64 = 80_621;
const K_INV_16: i64 = 53_274;

#[inline(always)]
fn fp(v: i64) -> i64 {
    (v + 32_768) >> 16
}

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn next_i64(&mut self) -> Option<i64> {
        let buf = self.buf;
        let len = buf.len();
        let mut p = self.pos;

        while p < len && buf[p] <= b' ' {
            p += 1;
        }
        if p >= len {
            self.pos = p;
            return None;
        }

        let neg = if buf[p] == b'-' {
            p += 1;
            true
        } else {
            if buf[p] == b'+' {
                p += 1;
            }
            false
        };

        let mut val: i64 = 0;
        while p < len && buf[p] >= b'0' && buf[p] <= b'9' {
            val = val * 10 + (buf[p] - b'0') as i64;
            p += 1;
        }
        self.pos = p;
        Some(if neg { -val } else { val })
    }
}

#[inline]
fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut idx = 20;
    let neg = v < 0;
    let mut u = v.unsigned_abs();
    while u > 0 {
        idx -= 1;
        tmp[idx] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    if neg {
        idx -= 1;
        tmp[idx] = b'-';
    }
    out.extend_from_slice(&tmp[idx..]);
}

fn cdf97_level(src: &[i64], s: &mut [i64], d: &mut [i64]) {
    let half = s.len();
    assert!(half > 0 && d.len() == half && src.len() == half * 2);

    // Splitt: s[i] = src[2i], d[i] = src[2i + 1]
    for ((si, di), pair) in s.iter_mut().zip(d.iter_mut()).zip(src.chunks_exact(2)) {
        *si = pair[0];
        *di = pair[1];
    }

    // Steg 1: Predict (alpha)
    for ((di, &s0), &s1) in d.iter_mut().zip(&s[..half - 1]).zip(&s[1..]) {
        *di += fp(ALPHA_16 * (s0 + s1));
    }
    d[half - 1] += fp(ALPHA_16 * (s[half - 1] + s[half - 1]));

    // Steg 2: Update (beta)
    s[0] += fp(BETA_16 * (d[0] + d[0]));
    for ((si, &d0), &d1) in s[1..].iter_mut().zip(&d[..half - 1]).zip(&d[1..]) {
        *si += fp(BETA_16 * (d0 + d1));
    }

    // Steg 3: Predict (gamma)
    for ((di, &s0), &s1) in d.iter_mut().zip(&s[..half - 1]).zip(&s[1..]) {
        *di += fp(GAMMA_16 * (s0 + s1));
    }
    d[half - 1] += fp(GAMMA_16 * (s[half - 1] + s[half - 1]));

    // Steg 4: Update (delta)
    s[0] += fp(DELTA_16 * (d[0] + d[0]));
    for ((si, &d0), &d1) in s[1..].iter_mut().zip(&d[..half - 1]).zip(&d[1..]) {
        *si += fp(DELTA_16 * (d0 + d1));
    }

    // Steg 5: Scaling
    for v in s.iter_mut() {
        *v = fp(K_INV_16 * *v);
    }
    for v in d.iter_mut() {
        *v = fp(K_16 * *v);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().lock().read_to_end(&mut input).unwrap();
    let mut sc = Scanner { buf: &input, pos: 0 };

    let Some(n) = sc.next_i64() else { return };
    let n = n as usize;
    if n == 0 {
        return;
    }
    let levels = sc.next_i64().unwrap() as usize;

    let mut cur = vec![0i64; n];
    for x in &mut cur {
        *x = sc.next_i64().unwrap();
    }

    let mut next_s = vec![0i64; n / 2];
    let mut out = vec![0i64; n];
    let mut m = n;

    for _ in 0..levels {
        let half = m / 2;
        cdf97_level(&cur[..m], &mut next_s[..half], &mut out[half..m]);
        std::mem::swap(&mut cur, &mut next_s);
        m = half;
    }
    out[..m].copy_from_slice(&cur[..m]);

    let mut buf = Vec::with_capacity(n * 6);
    for (i, &val) in out.iter().enumerate() {
        if i > 0 {
            buf.push(b' ');
        }
        push_i64(&mut buf, val);
    }
    buf.push(b'\n');

    io::stdout().lock().write_all(&buf).unwrap();
}
