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

fn fwht_radix4(a: &mut [i64], inv: bool) {
    let n = a.len();
    let bits = n.trailing_zeros();
    let mut h = 1usize;

    if bits & 1 == 1 {
        let mut i = 0;
        while i < n {
            let u = a[i];
            let v = a[i + 1];
            if inv {
                a[i] = (u + v) >> 1;
                a[i + 1] = (u - v) >> 1;
            } else {
                a[i] = u + v;
                a[i + 1] = u - v;
            }
            i += 2;
        }
        h = 2;
    }

    while h < n {
        let h2 = h << 1;
        let h3 = h + h2;
        let step = h << 2;
        let mut i = 0;
        while i < n {
            let i0 = i;
            let i1 = i + h;
            let i2 = i + h2;
            let i3 = i + h3;
            if inv {
                for j in 0..h {
                    let a0 = a[i0 + j];
                    let a1 = a[i1 + j];
                    let a2 = a[i2 + j];
                    let a3 = a[i3 + j];
                    let p0 = a0 + a1;
                    let m0 = a0 - a1;
                    let p1 = a2 + a3;
                    let m1 = a2 - a3;
                    a[i0 + j] = (p0 + p1) >> 2;
                    a[i1 + j] = (m0 + m1) >> 2;
                    a[i2 + j] = (p0 - p1) >> 2;
                    a[i3 + j] = (m0 - m1) >> 2;
                }
            } else {
                for j in 0..h {
                    let a0 = a[i0 + j];
                    let a1 = a[i1 + j];
                    let a2 = a[i2 + j];
                    let a3 = a[i3 + j];
                    let p0 = a0 + a1;
                    let m0 = a0 - a1;
                    let p1 = a2 + a3;
                    let m1 = a2 - a3;
                    a[i0 + j] = p0 + p1;
                    a[i1 + j] = m0 + m1;
                    a[i2 + j] = p0 - p1;
                    a[i3 + j] = m0 - m1;
                }
            }
            i += step;
        }
        h = step;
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
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64());
    }
    let mut b = Vec::with_capacity(n);
    for _ in 0..n {
        b.push(sc.next_i64());
    }

    fwht_radix4(&mut a, false);
    fwht_radix4(&mut b, false);
    for i in 0..n {
        a[i] *= b[i];
    }
    fwht_radix4(&mut a, true);

    let mut out = Vec::with_capacity(n * 10);
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

