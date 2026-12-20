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

#[inline]
fn push_i128(out: &mut Vec<u8>, mut x: i128) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 40];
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
    let k = sc.next_i64() as usize;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64());
    }

    if k == 0 {
        let sse: i128 = x.iter().map(|&v| (v as i128) * (v as i128)).sum();
        let mut out = Vec::with_capacity(n * 2 + 32);
        push_i128(&mut out, sse);
        out.push(b'\n');
        for i in 0..n {
            if i > 0 {
                out.push(b' ');
            }
            out.push(b'0');
        }
        out.push(b'\n');
        io::stdout().write_all(&out).unwrap();
        return;
    }
    if k == n {
        let mut out = Vec::with_capacity(n * 8 + 4);
        out.extend_from_slice(b"0\n");
        for (i, &v) in x.iter().enumerate() {
            if i > 0 {
                out.push(b' ');
            }
            push_i64(&mut out, v);
        }
        out.push(b'\n');
        io::stdout().write_all(&out).unwrap();
        return;
    }

    let levels = n.trailing_zeros() as usize;
    let mut c = x.clone();
    let mut tmp = vec![0i64; n];
    let mut m = n;
    for _ in 0..levels {
        let half = m >> 1;
        for i in 0..half {
            let ev = c[i << 1];
            let od = c[(i << 1) | 1];
            tmp[i] = (ev + od) >> 1;
            tmp[half + i] = ev - od;
        }
        c[..m].copy_from_slice(&tmp[..m]);
        m = half;
    }

    // O(N) selection of exact top-K indices (largest |c[i]|, smallest index on ties)
    let mut order: Vec<usize> = (0..n).collect();
    order.select_nth_unstable_by(k - 1, |&i, &j| {
        c[j].abs().cmp(&c[i].abs()).then_with(|| i.cmp(&j))
    });

    let mut kept = vec![0i64; n];
    for &idx in order.iter().take(k) {
        kept[idx] = c[idx];
    }

    m = 2;
    for _ in 0..levels {
        let half = m >> 1;
        for i in 0..half {
            let s = kept[i];
            let d = kept[half + i];
            let od = s - (d >> 1);
            tmp[i << 1] = od + d;
            tmp[(i << 1) | 1] = od;
        }
        kept[..m].copy_from_slice(&tmp[..m]);
        m <<= 1;
    }

    let mut sse = 0i128;
    for i in 0..n {
        let diff = (x[i] - kept[i]) as i128;
        sse += diff * diff;
    }

    let mut out = Vec::with_capacity(n * 8 + 32);
    push_i128(&mut out, sse);
    out.push(b'\n');
    for (i, &v) in kept.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

