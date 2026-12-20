use std::io::{self, Read, Write};

const HEX: &[u8; 16] = b"0123456789ABCDEF";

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

    let mut encoded = Vec::with_capacity(n * 4 + 16);
    for _ in 0..n {
        let mut x = sc.next_u64();
        while x >= 128 {
            encoded.push(((x & 0x7F) | 0x80) as u8);
            x >>= 7;
        }
        encoded.push(x as u8);
    }

    let mut out = Vec::with_capacity(encoded.len() * 3 + 1);
    for (idx, &b) in encoded.iter().enumerate() {
        if idx > 0 {
            out.push(b' ');
        }
        out.push(HEX[(b >> 4) as usize]);
        out.push(HEX[(b & 0x0F) as usize]);
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
