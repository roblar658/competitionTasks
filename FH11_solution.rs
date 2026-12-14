use std::f64::consts::PI;
use std::io::{self, Read};

const ZIGZAG_COLS: [[usize; 8]; 8] = [
    [0, 2, 3, 9, 10, 20, 21, 35],
    [1, 4, 8, 11, 19, 22, 34, 36],
    [5, 7, 12, 18, 23, 33, 37, 48],
    [6, 13, 17, 24, 32, 38, 47, 49],
    [14, 16, 25, 31, 39, 46, 50, 57],
    [15, 26, 30, 40, 45, 51, 56, 58],
    [27, 29, 41, 44, 52, 55, 59, 62],
    [28, 42, 43, 53, 54, 60, 61, 63],
];

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> Option<i64> {
        while self.pos < self.buf.len() && self.buf[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut neg = false;
        if self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        } else if self.buf[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < self.buf.len() && self.buf[self.pos].is_ascii_digit() {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(if neg { -val } else { val })
    }
}

#[inline]
fn sumprod(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let r_dim = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };
    let c_dim = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };

    let c2 = (2.0 * PI / 16.0).cos();
    let c4 = (4.0 * PI / 16.0).cos();
    let c6 = (6.0 * PI / 16.0).cos();
    let m2 = c2 - c6;
    let m4 = c2 + c6;

    // Lagrer transformerte verdier ferdig gruppert på (v, r_in_block, block_idx)
    // slik at Pass 2 får sammenhengende minneblokker uten strided kopiering.
    let block_rows = r_dim >> 3;
    let block_cols = c_dim >> 3;
    let num_blocks = block_rows * block_cols;
    let mut ts = vec![0.0_f64; 64 * num_blocks];

    // Pass 1: Horisontal AAN 1D DCT i registre per 8-pikslers radsegment
    for br in 0..block_rows {
        for r in 0..8 {
            for bc in 0..block_cols {
                let x0 = sc.next_i64().unwrap() as f64;
                let x1 = sc.next_i64().unwrap() as f64;
                let x2 = sc.next_i64().unwrap() as f64;
                let x3 = sc.next_i64().unwrap() as f64;
                let x4 = sc.next_i64().unwrap() as f64;
                let x5 = sc.next_i64().unwrap() as f64;
                let x6 = sc.next_i64().unwrap() as f64;
                let x7 = sc.next_i64().unwrap() as f64;

                let s0 = x0 + x7;
                let s1 = x1 + x6;
                let s2 = x2 + x5;
                let s3 = x3 + x4;
                let d0 = x0 - x7;
                let d1 = x1 - x6;
                let d2 = x2 - x5;
                let d3 = x3 - x4;

                let e0 = s0 + s3;
                let e1 = s1 + s2;
                let f0 = s0 - s3;
                let f1 = s1 - s2;
                let z1 = (f0 + f1) * c4;

                let a0 = d3 + d2;
                let a1 = d2 + d1;
                let a2 = d1 + d0;
                let z5 = (a0 - a2) * c6;
                let z2 = a0 * m2 + z5;
                let z4 = a2 * m4 + z5;
                let z3 = a1 * c4;
                let p0 = d0 + z3;
                let p1 = d0 - z3;

                let t = [
                    e0 + e1,
                    p0 + z4,
                    f0 + z1,
                    p1 - z2,
                    e0 - e1,
                    p1 + z2,
                    f0 - z1,
                    p0 - z4,
                ];

                let blk_idx = br * block_cols + bc;
                for v in 0..8 {
                    ts[(v * 8 + r) * num_blocks + blk_idx] = t[v];
                }
            }
        }
    }

    let s2 = [
        0.125,
        1.0 / (16.0 * (PI / 16.0).cos().powi(2)),
        1.0 / (16.0 * c2 * c2),
        1.0 / (16.0 * (3.0 * PI / 16.0).cos().powi(2)),
        0.125,
        1.0 / (16.0 * (5.0 * PI / 16.0).cos().powi(2)),
        1.0 / (16.0 * c6 * c6),
        1.0 / (16.0 * (7.0 * PI / 16.0).cos().powi(2)),
    ];

    // Kvadratiske vekter for øvre trekant av 8x8 Gram-matrisen (36 elementer per u)
    let mut w = [[0.0_f64; 36]; 8];
    for u in 0..8 {
        let alpha = if u == 0 { 0.125_f64.sqrt() } else { 0.5 };
        let mut cu = [0.0_f64; 8];
        for r in 0..8 {
            cu[r] = alpha * (PI * (2 * r + 1) as f64 * u as f64 / 16.0).cos();
        }
        let mut idx = 0;
        for r in 0..8 {
            for r2 in r..8 {
                w[u][idx] = if r == r2 {
                    cu[r] * cu[r]
                } else {
                    2.0 * cu[r] * cu[r2]
                };
                idx += 1;
            }
        }
    }

    // Pass 2: 8x8 Gram-matrise per kolonnefrekvens v
    let mut energy = [0.0_f64; 64];
    for v in 0..8 {
        let sv = s2[v];
        let zz_col = &ZIGZAG_COLS[v];
        let v_base = v * 8 * num_blocks;

        let mut g = [0.0_f64; 36];
        let mut idx = 0;
        for r in 0..8 {
            let yr = &ts[v_base + r * num_blocks..v_base + (r + 1) * num_blocks];
            for r2 in r..8 {
                let yr2 = &ts[v_base + r2 * num_blocks..v_base + (r2 + 1) * num_blocks];
                g[idx] = sumprod(yr, yr2);
                idx += 1;
            }
        }

        for u in 0..8 {
            energy[zz_col[u]] = sumprod(&w[u], &g) * sv;
        }
    }

    let dc_energy = energy[0].round_ties_even() as i64;
    let ac_energy = energy[1..].iter().sum::<f64>().round_ties_even() as i64;

    let mut indices: [usize; 63] = std::array::from_fn(|i| i + 1);
    indices.sort_by(|&a, &b| energy[b].total_cmp(&energy[a]));

    println!("{dc_energy} {ac_energy}");
    println!(
        "{} {} {} {} {}",
        indices[0], indices[1], indices[2], indices[3], indices[4]
    );
}
