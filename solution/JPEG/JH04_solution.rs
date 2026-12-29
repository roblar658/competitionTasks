use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let n = b.len();
        while self.pos < n && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < n && b[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < n && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        self.next_i64() as f64
    }

    #[inline]
    fn skip_token(&mut self) {
        let b = self.bytes;
        let n = b.len();
        while self.pos < n && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        while self.pos < n && b[self.pos] > b' ' {
            self.pos += 1;
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let br = sc.next_i64() as usize;
    let bc = sc.next_i64() as usize;
    let w = 2 * bc;
    let n_blocks = 4 * br * bc;

    let c1 = (PI / 16.0).cos();
    let s1 = (PI / 16.0).sin();
    let c2 = (2.0 * PI / 16.0).cos();
    let s2 = (2.0 * PI / 16.0).sin();
    let c3 = (3.0 * PI / 16.0).cos();
    let s3 = (3.0 * PI / 16.0).sin();

    let mut dc_vals = vec![0i64; n_blocks];
    let mut tot_h2_sq = 0.0f64;
    let mut h_mb0 = [[[0.0f64; 4]; 4]; 4];

    let idx10 = w;
    let idx11 = w + 1;

    // Temporary row buffers for rows 0..3 and 5..7 (excluding col 4)
    let mut r1 = [0.0f64; 7];
    let mut r2 = [0.0f64; 7];
    let mut r3 = [0.0f64; 7];
    let mut r5 = [0.0f64; 7];
    let mut r6 = [0.0f64; 7];
    let mut r7 = [0.0f64; 7];

    for b in 0..n_blocks {
        // Row 0 (skip col 4)
        let d00_i = sc.next_i64();
        dc_vals[b] = d00_i;
        let d00 = d00_i as f64;
        let d01 = sc.next_f64();
        let d02 = sc.next_f64();
        let d03 = sc.next_f64();
        sc.skip_token(); // col 4
        let d05 = sc.next_f64();
        let d06 = sc.next_f64();
        let d07 = sc.next_f64();

        // Rows 1, 2, 3 (each skips col 4; stored as [c0, c1, c2, c3, c5, c6, c7])
        for row in [&mut r1, &mut r2, &mut r3] {
            row[0] = sc.next_f64();
            row[1] = sc.next_f64();
            row[2] = sc.next_f64();
            row[3] = sc.next_f64();
            sc.skip_token();
            row[4] = sc.next_f64();
            row[5] = sc.next_f64();
            row[6] = sc.next_f64();
        }

        // Skip entire Row 4 (8 tokens)
        for _ in 0..8 {
            sc.skip_token();
        }

        // Rows 5, 6, 7
        for row in [&mut r5, &mut r6, &mut r7] {
            row[0] = sc.next_f64();
            row[1] = sc.next_f64();
            row[2] = sc.next_f64();
            row[3] = sc.next_f64();
            sc.skip_token();
            row[4] = sc.next_f64();
            row[5] = sc.next_f64();
            row[6] = sc.next_f64();
        }

        let h00 = d00;
        let h01 = c1 * d01 - s1 * d07;
        let h02 = c2 * d02 - s2 * d06;
        let h03 = c3 * d03 - s3 * d05;

        let t10 = c1 * r1[0] - s1 * r7[0];
        let t11 = c1 * r1[1] - s1 * r7[1];
        let t12 = c1 * r1[2] - s1 * r7[2];
        let t13 = c1 * r1[3] - s1 * r7[3];
        let t15 = c1 * r1[4] - s1 * r7[4];
        let t16 = c1 * r1[5] - s1 * r7[5];
        let t17 = c1 * r1[6] - s1 * r7[6];
        let h11 = c1 * t11 - s1 * t17;
        let h12 = c2 * t12 - s2 * t16;
        let h13 = c3 * t13 - s3 * t15;

        let t20 = c2 * r2[0] - s2 * r6[0];
        let t21 = c2 * r2[1] - s2 * r6[1];
        let t22 = c2 * r2[2] - s2 * r6[2];
        let t23 = c2 * r2[3] - s2 * r6[3];
        let t25 = c2 * r2[4] - s2 * r6[4];
        let t26 = c2 * r2[5] - s2 * r6[5];
        let t27 = c2 * r2[6] - s2 * r6[6];
        let h21 = c1 * t21 - s1 * t27;
        let h22 = c2 * t22 - s2 * t26;
        let h23 = c3 * t23 - s3 * t25;

        let t30 = c3 * r3[0] - s3 * r5[0];
        let t31 = c3 * r3[1] - s3 * r5[1];
        let t32 = c3 * r3[2] - s3 * r5[2];
        let t33 = c3 * r3[3] - s3 * r5[3];
        let t35 = c3 * r3[4] - s3 * r5[4];
        let t36 = c3 * r3[5] - s3 * r5[5];
        let t37 = c3 * r3[6] - s3 * r5[6];
        let h31 = c1 * t31 - s1 * t37;
        let h32 = c2 * t32 - s2 * t36;
        let h33 = c3 * t33 - s3 * t35;

        tot_h2_sq += h00 * h00 + h01 * h01 + h02 * h02 + h03 * h03
            + t10 * t10 + h11 * h11 + h12 * h12 + h13 * h13
            + t20 * t20 + h21 * h21 + h22 * h22 + h23 * h23
            + t30 * t30 + h31 * h31 + h32 * h32 + h33 * h33;

        let slot = if b == 0 {
            Some(0usize)
        } else if b == 1 {
            Some(1usize)
        } else if b == idx10 {
            Some(2usize)
        } else if b == idx11 {
            Some(3usize)
        } else {
            None
        };
        if let Some(k) = slot {
            h_mb0[k] = [
                [0.5 * h00, 0.5 * h01, 0.5 * h02, 0.5 * h03],
                [0.5 * t10, 0.5 * h11, 0.5 * h12, 0.5 * h13],
                [0.5 * t20, 0.5 * h21, 0.5 * h22, 0.5 * h23],
                [0.5 * t30, 0.5 * h31, 0.5 * h32, 0.5 * h33],
            ];
        }
    }

    let mut dc_sq_sum = 0i64;
    for mr in 0..br {
        let row0 = (mr << 1) * w;
        let row1 = row0 + w;
        for mc in 0..bc {
            let col0 = mc << 1;
            let s = dc_vals[row0 + col0]
                + dc_vals[row0 + col0 + 1]
                + dc_vals[row1 + col0]
                + dc_vals[row1 + col0 + 1];
            dc_sq_sum += s * s;
        }
    }
    let dc_energy = (dc_sq_sum as f64) * 0.0625;
    let ac_energy = tot_h2_sq * 0.25 - dc_energy;

    // Build A_L, A_R to reconstruct macroblock (0, 0)
    let inv_sqrt8 = 1.0 / 8.0f64.sqrt();
    let inv_sqrt2 = 1.0 / 2.0f64.sqrt();
    let mut c8 = [[0.0f64; 8]; 8];
    for (u, row) in c8.iter_mut().enumerate() {
        let au = if u == 0 { inv_sqrt8 } else { 0.5 };
        for (x, cell) in row.iter_mut().enumerate() {
            *cell = au * (((2 * x + 1) * u) as f64 * PI / 16.0).cos();
        }
    }
    let mut c4 = [[0.0f64; 4]; 4];
    for (m, row) in c4.iter_mut().enumerate() {
        let am = if m == 0 { 0.5 } else { inv_sqrt2 };
        for (r, cell) in row.iter_mut().enumerate() {
            *cell = am * (((2 * r + 1) * m) as f64 * PI / 8.0).cos();
        }
    }
    let mut al = [[0.0f64; 4]; 8];
    let mut ar = [[0.0f64; 4]; 8];
    for u in 0..8 {
        for m in 0..4 {
            let mut sl = 0.0;
            let mut sr = 0.0;
            for r in 0..4 {
                sl += c8[u][r] * c4[m][r];
                sr += c8[u][r + 4] * c4[m][r];
            }
            al[u][m] = sl;
            ar[u][m] = sr;
        }
    }

    let mut t_top = [[0.0f64; 8]; 4];
    let mut t_bot = [[0.0f64; 8]; 4];
    for m in 0..4 {
        for v in 0..8 {
            let mut st = 0.0;
            let mut sb = 0.0;
            for n in 0..4 {
                st += h_mb0[0][m][n] * al[v][n] + h_mb0[1][m][n] * ar[v][n];
                sb += h_mb0[2][m][n] * al[v][n] + h_mb0[3][m][n] * ar[v][n];
            }
            t_top[m][v] = st;
            t_bot[m][v] = sb;
        }
    }

    let mut out = String::with_capacity(512);
    let _ = writeln!(
        out,
        "{} {}",
        dc_energy.round() as i64,
        ac_energy.round() as i64
    );
    for u in 0..8 {
        for v in 0..8 {
            let mut val = 0.0;
            for m in 0..4 {
                val += al[u][m] * t_top[m][v] + ar[u][m] * t_bot[m][v];
            }
            if v > 0 {
                out.push(' ');
            }
            let _ = write!(out, "{}", val.round() as i64);
        }
        out.push('\n');
    }
    print!("{}", out);
}
