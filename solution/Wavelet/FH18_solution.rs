use std::io::{self, Read};

const H: [f64; 6] = [
    0.3326705529500826,
    0.8068915093110925,
    0.4598775021184915,
    -0.1350110200102546,
    -0.0854412738820267,
    0.0352262918857096,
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
    let thresh = sc.next_i64() as f64;
    let mut a = Vec::with_capacity(n);
    let mut e_tot = 0.0f64;
    for _ in 0..n {
        let v = sc.next_i64() as f64;
        e_tot += v * v;
        a.push(v);
    }
    if e_tot == 0.0 {
        println!("0 0");
        return;
    }

    let g = [H[5], -H[4], H[3], -H[2], H[1], -H[0]];
    let mut kept = 0usize;
    let mut e_kept = 0.0f64;
    let mut m = n;
    let mut nxt = vec![0.0f64; n >> 1];

    for _ in 0..levels {
        let half = m >> 1;
        if m >= 6 {
            let lim = half - 2;
            for i in 0..lim {
                let j = i << 1;
                let (v0, v1, v2, v3, v4, v5) =
                    (a[j], a[j + 1], a[j + 2], a[j + 3], a[j + 4], a[j + 5]);
                nxt[i] = H[0] * v0 + H[1] * v1 + H[2] * v2 + H[3] * v3 + H[4] * v4 + H[5] * v5;
                let dv = g[0] * v0 + g[1] * v1 + g[2] * v2 + g[3] * v3 + g[4] * v4 + g[5] * v5;
                if dv.abs() >= thresh {
                    kept += 1;
                    e_kept += dv * dv;
                }
            }
            for i in lim..half {
                let j = i << 1;
                let v0 = a[j];
                let v1 = a[j + 1];
                let v2 = a[(j + 2) % m];
                let v3 = a[(j + 3) % m];
                let v4 = a[(j + 4) % m];
                let v5 = a[(j + 5) % m];
                nxt[i] = H[0] * v0 + H[1] * v1 + H[2] * v2 + H[3] * v3 + H[4] * v4 + H[5] * v5;
                let dv = g[0] * v0 + g[1] * v1 + g[2] * v2 + g[3] * v3 + g[4] * v4 + g[5] * v5;
                if dv.abs() >= thresh {
                    kept += 1;
                    e_kept += dv * dv;
                }
            }
        } else {
            for i in 0..half {
                let j = i << 1;
                let v0 = a[j % m];
                let v1 = a[(j + 1) % m];
                let v2 = a[(j + 2) % m];
                let v3 = a[(j + 3) % m];
                let v4 = a[(j + 4) % m];
                let v5 = a[(j + 5) % m];
                nxt[i] = H[0] * v0 + H[1] * v1 + H[2] * v2 + H[3] * v3 + H[4] * v4 + H[5] * v5;
                let dv = g[0] * v0 + g[1] * v1 + g[2] * v2 + g[3] * v3 + g[4] * v4 + g[5] * v5;
                if dv.abs() >= thresh {
                    kept += 1;
                    e_kept += dv * dv;
                }
            }
        }
        a[..half].copy_from_slice(&nxt[..half]);
        m = half;
    }

    for &v in &a[..m] {
        if v.abs() >= thresh {
            kept += 1;
            e_kept += v * v;
        }
    }

    let pct = (10000.0 * e_kept / e_tot).round() as i64;
    println!("{} {}", kept, pct);
}
