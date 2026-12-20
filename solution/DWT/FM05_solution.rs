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
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64());
    }

    let mut lens = Vec::with_capacity(levels);
    let mut m = n;
    for _ in 0..levels {
        if m < 2 {
            break;
        }
        lens.push(m);
        m = (m + 1) >> 1;
    }

    let mut s = vec![0i64; (n + 1) >> 1];
    let mut d = vec![0i64; n >> 1];
    for &ln in lens.iter().rev() {
        let e = (ln + 1) >> 1;
        let o = ln >> 1;
        s[..e].copy_from_slice(&a[..e]);
        d[..o].copy_from_slice(&a[e..ln]);

        s[0] -= (d[0] + d[0] + 2) >> 2;
        for i in 1..o {
            s[i] -= (d[i - 1] + d[i] + 2) >> 2;
        }
        if e > o {
            s[o] -= (d[o - 1] + d[o - 1] + 2) >> 2;
        }

        for i in 0..(o - 1) {
            d[i] += (s[i] + s[i + 1]) >> 1;
        }
        let sr_last = if o < e { s[o] } else { s[e - 1] };
        d[o - 1] += (s[o - 1] + sr_last) >> 1;

        for i in 0..e {
            a[i << 1] = s[i];
        }
        for i in 0..o {
            a[(i << 1) | 1] = d[i];
        }
    }

    let mut out = Vec::with_capacity(n * 8);
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

