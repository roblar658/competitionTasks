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
    fn next_u64(&mut self) -> u64 {
        let b = self.buf;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val: u64 = 0;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let n = sc.next_u64() as usize;

    let mut out = Vec::with_capacity(n * 24 + 16);
    for _ in 0..n {
        let x = sc.next_u64();
        let k = (63 - x.leading_zeros()) as usize;
        out.resize(out.len() + k, b'0');
        for b in (0..=k).rev() {
            out.push(b'0' + ((x >> b) & 1) as u8);
        }
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
