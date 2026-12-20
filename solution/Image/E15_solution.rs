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
    let k = sc.next_usize() as u32;

    let mut table = [b'0'; 256];
    for p in 0..256 {
        if ((p >> k) & 1) == 1 {
            table[p] = b'1';
        }
    }

    let mut out = Vec::with_capacity(n + 24);
    let mut runs = 0usize;
    let mut prev = 0u8;
    for _ in 0..n {
        let p = sc.next_usize();
        let ch = table[p];
        out.push(ch);
        if ch != prev {
            runs += 1;
            prev = ch;
        }
    }
    out.push(b'\n');
    let runs_str = runs.to_string();
    out.extend_from_slice(runs_str.as_bytes());
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
