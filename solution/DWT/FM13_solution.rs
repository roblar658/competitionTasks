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

    let mut next_a = vec![0i64; n];
    let mut details_buf = Vec::with_capacity(levels * n * 7);
    let mut stride = 1usize;

    for _ in 0..levels {
        let sh = stride % n;
        let split = n - sh;
        for i in 0..split {
            let u = a[i];
            let v = a[i + sh];
            next_a[i] = u + v;
            if i > 0 {
                details_buf.push(b' ');
            }
            push_i64(&mut details_buf, u - v);
        }
        for i in split..n {
            let u = a[i];
            let v = a[i - split];
            next_a[i] = u + v;
            if i > 0 {
                details_buf.push(b' ');
            }
            push_i64(&mut details_buf, u - v);
        }
        details_buf.push(b'\n');
        std::mem::swap(&mut a, &mut next_a);
        stride <<= 1;
    }

    let mut out = Vec::with_capacity(n * 8 + details_buf.len());
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    out.extend_from_slice(&details_buf);
    io::stdout().write_all(&out).unwrap();
}

