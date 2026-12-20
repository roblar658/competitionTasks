use std::io::{self, Read, Write};

struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }
    #[inline]
    fn skip_ws(&mut self) {
        let b = self.b;
        let len = b.len();
        while self.i < len && b[self.i] <= b' ' {
            self.i += 1;
        }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let b = self.b;
        let len = b.len();
        let mut neg = false;
        if self.i < len && b[self.i] == b'-' {
            neg = true;
            self.i += 1;
        }
        let mut v: i64 = 0;
        while self.i < len && b[self.i] > b' ' {
            v = v * 10 + (b[self.i] - b'0') as i64;
            self.i += 1;
        }
        if neg { -v } else { v }
    }
    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_i64() as usize
    }
}

#[inline]
fn push_u64(out: &mut Vec<u8>, mut u: u64) {
    if u == 0 {
        out.push(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut k = 20;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let t = sc.next_i64();
    let nt = -t;
    let mut zt = vec![false; n];
    for slot in &mut zt {
        let v = sc.next_i64();
        *slot = v > nt && v < t;
    }
    zt[0] = false;
    for i in (1..(n >> 1)).rev() {
        if zt[i] {
            zt[i] = zt[i << 1] && zt[(i << 1) | 1];
        }
    }
    let mut roots = Vec::new();
    for i in 1..n {
        if zt[i] && !zt[i >> 1] {
            roots.push(i);
        }
    }
    if roots.is_empty() {
        io::stdout().lock().write_all(b"0\nNONE\n").unwrap();
    } else {
        let mut out = Vec::with_capacity(roots.len() * 6 + 16);
        push_u64(&mut out, roots.len() as u64);
        out.push(b'\n');
        for (idx, &r) in roots.iter().enumerate() {
            if idx > 0 {
                out.push(b' ');
            }
            push_u64(&mut out, r as u64);
        }
        out.push(b'\n');
        io::stdout().lock().write_all(&out).unwrap();
    }
}
