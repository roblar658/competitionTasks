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
    fn next_u32(&mut self) -> u32 {
        let b = self.buf;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val: u32 = 0;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as u32;
            self.pos += 1;
        }
        val
    }
}

#[inline]
fn push_u64(out: &mut Vec<u8>, mut u: u64) {
    let mut tmp = [0u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        tmp[i] = b'0' + (u % 10) as u8;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let n = sc.next_u32() as usize;

    let mut out = Vec::with_capacity(n * 8 + 32);
    let mut prev: u32 = 0;
    let mut total_ones: u64 = 0;
    for i in 0..n {
        if i > 0 {
            out.push(b' ');
        }
        let x = sc.next_u32();
        let v = x ^ prev;
        prev = x;
        total_ones += v.count_ones() as u64;
        push_u64(&mut out, v as u64);
    }
    out.push(b'\n');
    push_u64(&mut out, total_ones);
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
