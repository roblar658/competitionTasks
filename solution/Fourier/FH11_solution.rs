use std::f64::consts::PI;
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

#[inline]
fn aan_1d(x: [f64; 8], c4: f64, c6: f64, m2: f64, m4: f64) -> [f64; 8] {
    let s0 = x[0] + x[7];
    let s1 = x[1] + x[6];
    let s2 = x[2] + x[5];
    let s3 = x[3] + x[4];
    let d0 = x[0] - x[7];
    let d1 = x[1] - x[6];
    let d2 = x[2] - x[5];
    let d3 = x[3] - x[4];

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

    [
        e0 + e1,
        p0 + z4,
        f0 + z1,
        p1 - z2,
        e0 - e1,
        p1 + z2,
        f0 - z1,
        p0 - z4,
    ]
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let r = sc.next_i64() as usize;
    let c = sc.next_i64() as usize;
    let mut img = Vec::with_capacity(r * c);
    for _ in 0..(r * c) {
        img.push(sc.next_i64() as f64);
    }

    let c2 = (2.0 * PI / 16.0).cos();
    let c4 = (4.0 * PI / 16.0).cos();
    let c6 = (6.0 * PI / 16.0).cos();
    let m2 = c2 - c6;
    let m4 = c2 + c6;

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

    let mut raw_e = [[0.0f64; 8]; 8];
    for br in (0..r).step_by(8) {
        for bc in (0..c).step_by(8) {
            let mut tmp = [[0.0f64; 8]; 8];
            for i in 0..8 {
                let off = (br + i) * c + bc;
                let row = [
                    img[off],
                    img[off + 1],
                    img[off + 2],
                    img[off + 3],
                    img[off + 4],
                    img[off + 5],
                    img[off + 6],
                    img[off + 7],
                ];
                tmp[i] = aan_1d(row, c4, c6, m2, m4);
            }
            for v in 0..8 {
                let col = [
                    tmp[0][v], tmp[1][v], tmp[2][v], tmp[3][v],
                    tmp[4][v], tmp[5][v], tmp[6][v], tmp[7][v],
                ];
                let d_col = aan_1d(col, c4, c6, m2, m4);
                for u in 0..8 {
                    raw_e[u][v] += d_col[u] * d_col[u];
                }
            }
        }
    }

    let mut z_energy = [0.0f64; 64];
    let mut idx = 0usize;
    for s in 0..=14usize {
        let u_min = s.saturating_sub(7);
        let u_max = s.min(7);
        if (s & 1) == 0 {
            for u in (u_min..=u_max).rev() {
                let v = s - u;
                z_energy[idx] = raw_e[u][v] * s2[u] * s2[v];
                idx += 1;
            }
        } else {
            for u in u_min..=u_max {
                let v = s - u;
                z_energy[idx] = raw_e[u][v] * s2[u] * s2[v];
                idx += 1;
            }
        }
    }

    let dc_e = z_energy[0];
    let ac_e: f64 = z_energy[1..].iter().sum();
    let mut ac_list: Vec<(usize, f64)> = (1..64).map(|z| (z, z_energy[z])).collect();
    ac_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then_with(|| a.0.cmp(&b.0)));

    println!("{} {}", dc_e.round() as i64, ac_e.round() as i64);
    println!(
        "{} {} {} {} {}",
        ac_list[0].0, ac_list[1].0, ac_list[2].0, ac_list[3].0, ac_list[4].0
    );
}
