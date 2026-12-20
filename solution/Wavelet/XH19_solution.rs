use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const H0: f64 = 0.3326705529500826;
const H1: f64 = 0.8068915093110925;
const H2: f64 = 0.4598775021184915;
const H3: f64 = -0.1350110200102546;
const H4: f64 = -0.0854412738820267;
const H5: f64 = 0.0352262918857096;

const G0: f64 = H5;
const G1: f64 = -H4;
const G2: f64 = H3;
const G3: f64 = -H2;
const G4: f64 = H1;
const G5: f64 = -H0;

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

    let mut mat = Vec::with_capacity(n * n);
    let mut e_cur = 0.0f64;
    for _ in 0..(n * n) {
        let v = sc.next_i64() as f64;
        e_cur += v * v;
        mat.push(v);
    }

    let mut a_rows = vec![0.0f64; n * (n >> 1)];
    let mut d_rows = vec![0.0f64; n * (n >> 1)];
    let mut ll_mat = vec![0.0f64; (n >> 1) * (n >> 1)];
    let mut level_triples: Vec<(f64, f64, f64)> = Vec::with_capacity(levels);

    let mut m = n;
    for _ in 0..levels {
        let half = m >> 1;
        let mut e_a = 0.0f64;

        // 1. Row-wise 1D periodic db3 DWT -> split into A_row (m x half) and D_row (m x half)
        if m >= 6 {
            let lim = half - 2;
            for r in 0..m {
                let row = &mat[r * m..(r + 1) * m];
                let ra = &mut a_rows[r * half..(r + 1) * half];
                let rd = &mut d_rows[r * half..(r + 1) * half];
                for i in 0..lim {
                    let j = i << 1;
                    let (v0, v1, v2, v3, v4, v5) =
                        (row[j], row[j + 1], row[j + 2], row[j + 3], row[j + 4], row[j + 5]);
                    let av = H0 * v0 + H1 * v1 + H2 * v2 + H3 * v3 + H4 * v4 + H5 * v5;
                    let dv = G0 * v0 + G1 * v1 + G2 * v2 + G3 * v3 + G4 * v4 + G5 * v5;
                    ra[i] = av;
                    rd[i] = dv;
                    e_a += av * av;
                }
                for i in lim..half {
                    let j = i << 1;
                    let v0 = row[j];
                    let v1 = row[j + 1];
                    let v2 = row[(j + 2) % m];
                    let v3 = row[(j + 3) % m];
                    let v4 = row[(j + 4) % m];
                    let v5 = row[(j + 5) % m];
                    let av = H0 * v0 + H1 * v1 + H2 * v2 + H3 * v3 + H4 * v4 + H5 * v5;
                    let dv = G0 * v0 + G1 * v1 + G2 * v2 + G3 * v3 + G4 * v4 + G5 * v5;
                    ra[i] = av;
                    rd[i] = dv;
                    e_a += av * av;
                }
            }
        } else {
            for r in 0..m {
                let row = &mat[r * m..(r + 1) * m];
                let ra = &mut a_rows[r * half..(r + 1) * half];
                let rd = &mut d_rows[r * half..(r + 1) * half];
                for i in 0..half {
                    let j = i << 1;
                    let v0 = row[j % m];
                    let v1 = row[(j + 1) % m];
                    let v2 = row[(j + 2) % m];
                    let v3 = row[(j + 3) % m];
                    let v4 = row[(j + 4) % m];
                    let v5 = row[(j + 5) % m];
                    let av = H0 * v0 + H1 * v1 + H2 * v2 + H3 * v3 + H4 * v4 + H5 * v5;
                    let dv = G0 * v0 + G1 * v1 + G2 * v2 + G3 * v3 + G4 * v4 + G5 * v5;
                    ra[i] = av;
                    rd[i] = dv;
                    e_a += av * av;
                }
            }
        }

        let e_d = e_cur - e_a;

        // 2. Row-vectorized column LOW-PASS only (Parseval subtraction eliminates HL and HH!)
        let mut e_ll = 0.0f64;
        let mut e_lh = 0.0f64;
        for i in 0..half {
            let j = i << 1;
            let r0 = (j % m) * half;
            let r1 = ((j + 1) % m) * half;
            let r2 = ((j + 2) % m) * half;
            let r3 = ((j + 3) % m) * half;
            let r4 = ((j + 4) % m) * half;
            let r5 = ((j + 5) % m) * half;

            let dst = &mut ll_mat[i * half..(i + 1) * half];
            for c in 0..half {
                let llv = H0 * a_rows[r0 + c]
                    + H1 * a_rows[r1 + c]
                    + H2 * a_rows[r2 + c]
                    + H3 * a_rows[r3 + c]
                    + H4 * a_rows[r4 + c]
                    + H5 * a_rows[r5 + c];
                dst[c] = llv;
                e_ll += llv * llv;

                let lhv = H0 * d_rows[r0 + c]
                    + H1 * d_rows[r1 + c]
                    + H2 * d_rows[r2 + c]
                    + H3 * d_rows[r3 + c]
                    + H4 * d_rows[r4 + c]
                    + H5 * d_rows[r5 + c];
                e_lh += lhv * lhv;
            }
        }

        let e_hl = e_a - e_ll;
        let e_hh = e_d - e_lh;
        level_triples.push((e_lh, e_hl, e_hh));

        let next_sz = half * half;
        mat[..next_sz].copy_from_slice(&ll_mat[..next_sz]);
        e_cur = e_ll;
        m = half;
    }

    let mut out = String::with_capacity(64);
    let _ = write!(out, "{}", e_cur.round() as i64);
    for &(e_lh, e_hl, e_hh) in level_triples.iter().rev() {
        let _ = write!(
            out,
            " {} {} {}",
            e_lh.round() as i64,
            e_hl.round() as i64,
            e_hh.round() as i64
        );
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
