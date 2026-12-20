use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        let b = self.buf;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0usize;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let n = sc.next_usize();

    let mut alpha = [0u8; 26];
    for i in 0..26 {
        alpha[i] = b'a' + i as u8;
    }
    let mut front = b'a';

    let mut out = Vec::with_capacity(n + 1);
    for _ in 0..n {
        let p = sc.next_usize();
        if p != 0 {
            front = alpha[p];
            alpha.copy_within(0..p, 1);
            alpha[0] = front;
        }
        out.push(front);
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
