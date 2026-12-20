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

    let mut tot_orig: u128 = 0;
    let mut tot_comp: u128 = 0;
    let mut shrunk: usize = 0;
    for _ in 0..n {
        let o = sc.next_u64();
        let c = sc.next_u64();
        tot_orig += o as u128;
        tot_comp += c as u128;
        if c < o {
            shrunk += 1;
        }
    }
    let saved: i128 = tot_orig as i128 - tot_comp as i128;
    let rate: u128 = (tot_comp * 10_000) / tot_orig;

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{} {} {} {} {}", tot_orig, tot_comp, saved, rate, shrunk).unwrap();
}
