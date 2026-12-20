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
    let n = sc.next_u64();

    let mut mx: u64 = 0;
    for _ in 0..n {
        let x = sc.next_u64();
        if x > mx {
            mx = x;
        }
    }
    let bits: u64 = if mx == 0 {
        1
    } else {
        (64 - mx.leading_zeros()) as u64
    };
    let packed = (n * bits + 7) >> 3;
    let saved = (n << 2) - packed;

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{} {} {}", bits, packed, saved).unwrap();
}
