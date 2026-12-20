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

#[inline]
fn push_i64(out: &mut Vec<u8>, mut x: i64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    if x < 0 {
        out.push(b'-');
        x = -x;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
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
    let mut grid = Vec::with_capacity(n * n);
    for _ in 0..(n * n) {
        grid.push(sc.next_i64());
    }

    let mut row_tmp = vec![0i64; n];
    let mut col_tmp = vec![0i64; n * n];
    let mut m = n;

    for _ in 0..levels {
        let half = m >> 1;
        // Row-wise Haar S-transform on top-left m x m
        for r in 0..m {
            let base = r * n;
            for j in 0..half {
                let ev = grid[base + (j << 1)];
                let od = grid[base + (j << 1) + 1];
                row_tmp[j] = (ev + od) >> 1;
                row_tmp[half + j] = ev - od;
            }
            grid[base..base + m].copy_from_slice(&row_tmp[..m]);
        }
        // Cache-friendly row-pair column Haar S-transform (ZERO transpose!)
        for r in 0..half {
            let re = (r << 1) * n;
            let ro = ((r << 1) + 1) * n;
            let ds = r * m;
            let dd = (half + r) * m;
            for c in 0..m {
                let ev = grid[re + c];
                let od = grid[ro + c];
                col_tmp[ds + c] = (ev + od) >> 1;
                col_tmp[dd + c] = ev - od;
            }
        }
        for r in 0..m {
            let dst = r * n;
            let src = r * m;
            grid[dst..dst + m].copy_from_slice(&col_tmp[src..src + m]);
        }
        m = half;
    }

    let mut out = Vec::with_capacity(n * n * 7);
    for r in 0..n {
        let base = r * n;
        for c in 0..n {
            if c > 0 {
                out.push(b' ');
            }
            push_i64(&mut out, grid[base + c]);
        }
        out.push(b'\n');
    }
    io::stdout().write_all(&out).unwrap();
}

