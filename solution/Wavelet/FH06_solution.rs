use std::fmt::Write;
use std::io::{self, Read};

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
    let mut cur = Vec::with_capacity(n * n);
    for _ in 0..(n * n) {
        cur.push(sc.next_i64() as f64);
    }

    let s3 = 3.0_f64.sqrt();
    let denom = 4.0 * 2.0_f64.sqrt();
    let h0 = (1.0 + s3) / denom;
    let h1 = (3.0 + s3) / denom;
    let h2 = (3.0 - s3) / denom;
    let h3 = (1.0 - s3) / denom;
    let (g0, g1, g2, g3) = (h3, -h2, h1, -h0);

    let mut rev_energies = Vec::with_capacity(3 * levels + 1);
    let mut m = n;
    let mut e_ll = 0.0f64;

    for _ in 0..levels {
        let half = m >> 1;
        let mut rl = vec![0.0f64; m * half];
        let mut rr = vec![0.0f64; m * half];
        let mut e_left = 0.0f64;
        let mut e_right = 0.0f64;

        for r in 0..m {
            let row = &cur[r * m..(r + 1) * m];
            let l_out = &mut rl[r * half..(r + 1) * half];
            let r_out = &mut rr[r * half..(r + 1) * half];
            for i in 0..half - 1 {
                let j = i << 1;
                let (v0, v1, v2, v3) = (row[j], row[j + 1], row[j + 2], row[j + 3]);
                let av = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3;
                let dv = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3;
                l_out[i] = av;
                r_out[i] = dv;
                e_left += av * av;
                e_right += dv * dv;
            }
            let j = m - 2;
            let (v0, v1, v2, v3) = (row[j], row[j + 1], row[0], row[1]);
            let av = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3;
            let dv = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3;
            l_out[half - 1] = av;
            r_out[half - 1] = dv;
            e_left += av * av;
            e_right += dv * dv;
        }

        // Column low-pass only + Parseval subtraction for HL and HH
        let mut ll = vec![0.0f64; half * half];
        e_ll = 0.0;
        let mut e_lh = 0.0f64;

        for i in 0..half {
            let i0 = (i << 1) * half;
            let i1 = ((i << 1) + 1) * half;
            let i2 = (((i << 1) + 2) % m) * half;
            let i3 = (((i << 1) + 3) % m) * half;
            let dst = i * half;
            for c in 0..half {
                let lv = h0 * rl[i0 + c] + h1 * rl[i1 + c] + h2 * rl[i2 + c] + h3 * rl[i3 + c];
                ll[dst + c] = lv;
                e_ll += lv * lv;

                let rv = h0 * rr[i0 + c] + h1 * rr[i1 + c] + h2 * rr[i2 + c] + h3 * rr[i3 + c];
                e_lh += rv * rv;
            }
        }

        rev_energies.push(e_right - e_lh);
        rev_energies.push(e_left - e_ll);
        rev_energies.push(e_lh);
        cur = ll;
        m = half;
    }

    rev_energies.push(e_ll);
    rev_energies.reverse();

    let mut out = String::new();
    for (i, &e) in rev_energies.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", e.round() as i64).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
