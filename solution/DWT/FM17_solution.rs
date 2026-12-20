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
    let r = sc.next_i64() as usize;
    let c = sc.next_i64() as usize;
    let mut grid = Vec::with_capacity(r * c);
    for _ in 0..(r * c) {
        grid.push(sc.next_i64());
    }

    // 1. Row-wise 1D Le Gall 5/3 lifting
    let e_c = (c + 1) >> 1;
    let o_c = c >> 1;
    let mut rs = vec![0i64; e_c];
    let mut rd = vec![0i64; o_c];
    for row_idx in 0..r {
        let base = row_idx * c;
        for j in 0..e_c {
            rs[j] = grid[base + (j << 1)];
        }
        for j in 0..o_c {
            rd[j] = grid[base + (j << 1) + 1];
        }
        for j in 0..(o_c - 1) {
            rd[j] -= (rs[j] + rs[j + 1]) >> 1;
        }
        let sr_last = if o_c < e_c { rs[o_c] } else { rs[e_c - 1] };
        rd[o_c - 1] -= (rs[o_c - 1] + sr_last) >> 1;

        rs[0] += (rd[0] + rd[0] + 2) >> 2;
        for j in 1..o_c {
            rs[j] += (rd[j - 1] + rd[j] + 2) >> 2;
        }
        if e_c > o_c {
            rs[o_c] += (rd[o_c - 1] + rd[o_c - 1] + 2) >> 2;
        }
        grid[base..base + e_c].copy_from_slice(&rs);
        grid[base + e_c..base + c].copy_from_slice(&rd);
    }

    // 2. Cache-friendly row-pair column Le Gall 5/3 (ZERO transpose!)
    let e_r = (r + 1) >> 1;
    let o_r = r >> 1;
    let mut s_rows = vec![0i64; e_r * c];
    let mut d_rows = vec![0i64; o_r * c];
    for i in 0..e_r {
        let src = (i << 1) * c;
        s_rows[i * c..(i + 1) * c].copy_from_slice(&grid[src..src + c]);
    }
    for i in 0..o_r {
        let src = ((i << 1) + 1) * c;
        d_rows[i * c..(i + 1) * c].copy_from_slice(&grid[src..src + c]);
    }

    for i in 0..o_r {
        let s0 = i * c;
        let s1 = if i + 1 < e_r { (i + 1) * c } else { (e_r - 1) * c };
        let di = i * c;
        for j in 0..c {
            d_rows[di + j] -= (s_rows[s0 + j] + s_rows[s1 + j]) >> 1;
        }
    }
    for i in 0..e_r {
        let dl = if i == 0 { 0 } else { (i - 1) * c };
        let dr = if i < o_r { i * c } else { (o_r - 1) * c };
        let si = i * c;
        for j in 0..c {
            s_rows[si + j] += (d_rows[dl + j] + d_rows[dr + j] + 2) >> 2;
        }
    }

    let mut out = Vec::with_capacity(r * c * 7);
    for i in 0..e_r {
        let base = i * c;
        for j in 0..c {
            if j > 0 {
                out.push(b' ');
            }
            push_i64(&mut out, s_rows[base + j]);
        }
        out.push(b'\n');
    }
    for i in 0..o_r {
        let base = i * c;
        for j in 0..c {
            if j > 0 {
                out.push(b' ');
            }
            push_i64(&mut out, d_rows[base + j]);
        }
        out.push(b'\n');
    }
    io::stdout().write_all(&out).unwrap();
}

