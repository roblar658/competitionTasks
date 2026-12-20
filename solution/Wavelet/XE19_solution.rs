use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline(always)]
    fn next_abs_u64(&mut self) -> Option<u64> {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        if self.buf[self.pos] == b'-' {
            self.pos += 1;
        }
        let mut v = 0u64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        Some(v)
    }
}

#[inline(always)]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 20;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(n) = sc.next_abs_u64() else { return };
    let n = n as usize;
    let q = sc.next_abs_u64().unwrap() as usize;

    let mut abs_d = Vec::with_capacity(n);
    for _ in 0..n {
        abs_d.push(sc.next_abs_u64().unwrap());
    }
    abs_d.sort_unstable();

    let mut out = Vec::with_capacity(q * 6 + 4);
    for i in 0..q {
        if i > 0 {
            out.push(b' ');
        }
        let t = sc.next_abs_u64().unwrap();
        let idx = abs_d.partition_point(|&x| x < t);
        push_usize(&mut out, n - idx);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
