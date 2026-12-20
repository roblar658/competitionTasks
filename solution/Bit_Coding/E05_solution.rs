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
    fn next_i64(&mut self) -> i64 {
        let b = self.buf;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < len && b[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val: u64 = 0;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        if neg {
            val.wrapping_neg() as i64
        } else {
            val as i64
        }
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
    let n = sc.next_i64() as usize;

    let mut out = Vec::with_capacity(n * 8 + 16);
    for i in 0..n {
        if i > 0 {
            out.push(b' ');
        }
        let x = sc.next_i64();
        let z: u64 = if x >= 0 {
            (x as u64) << 1
        } else {
            (x.unsigned_abs() << 1) - 1
        };
        push_u64(&mut out, z);
    }
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
