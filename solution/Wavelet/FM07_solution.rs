use std::io::{self, Read, Write};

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
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let neg = if self.pos < len && b[self.pos] == b'-' {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut val = 0i64;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    if buf.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&buf);
    let n = sc.next_i64() as usize;
    let levels = sc.next_i64() as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64() as f64);
    }

    let s3 = 3.0_f64.sqrt();
    let denom = 4.0 * 2.0_f64.sqrt();
    let h0 = (1.0 + s3) / denom;
    let h1 = (3.0 + s3) / denom;
    let h2 = (3.0 - s3) / denom;
    let h3 = (1.0 - s3) / denom;
    let g0 = h3;
    let g1 = -h2;
    let g2 = h1;
    let g3 = -h0;

    let mut next = vec![0.0_f64; n >> 1];
    let mut detail_energies = Vec::with_capacity(levels);
    let mut m = n;

    for _ in 0..levels {
        let half = m >> 1;
        let mut ed = 0.0_f64;
        for i in 0..(half - 1) {
            let p = i << 1;
            let v0 = a[p];
            let v1 = a[p + 1];
            let v2 = a[p + 2];
            let v3 = a[p + 3];
            next[i] = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3;
            let d = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3;
            ed += d * d;
        }
        let p = (half - 1) << 1;
        let v0 = a[p];
        let v1 = a[p + 1];
        let v2 = a[0];
        let v3 = a[1];
        next[half - 1] = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3;
        let d = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3;
        ed += d * d;

        detail_energies.push(ed.round() as i64);
        a[..half].copy_from_slice(&next[..half]);
        m = half;
    }

    let ea: f64 = a[..m].iter().map(|&v| v * v).sum();
    let mut out = String::with_capacity((levels + 1) * 16);
    use std::fmt::Write as _;
    let _ = write!(out, "{}", ea.round() as i64);
    for &e in detail_energies.iter().rev() {
        let _ = write!(out, " {}", e);
    }
    out.push('\n');
    io::stdout().write_all(out.as_bytes()).unwrap();
}

