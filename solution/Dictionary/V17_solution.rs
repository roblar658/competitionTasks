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
    fn next_u64(&mut self) -> Option<u64> {
        let n = self.buf.len();
        while self.pos < n && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= n {
            return None;
        }
        let mut x = 0u64;
        while self.pos < n && self.buf[self.pos] > b' ' {
            x = x * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        Some(x)
    }

    #[inline(always)]
    fn next_byte(&mut self) -> Option<u8> {
        let n = self.buf.len();
        while self.pos < n && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= n {
            return None;
        }
        let b = self.buf[self.pos];
        while self.pos < n && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        Some(b)
    }
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 21);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let Some(r_u) = sc.next_u64() else { return };
    let r = r_u as usize;

    const CAP: u64 = 2_000_000_000_000_000_000;
    // Flat llen/left/right arrays (llen[i] == 0 indicates terminal; matching Python winner V17 cand#1)
    let mut left = vec![0u32; r + 1];
    let mut right = vec![0u32; r + 1];
    let mut lens = vec![0u64; r + 1];
    let mut llen = vec![0u64; r + 1];

    for i in 1..=r {
        let kind = sc.next_byte().unwrap();
        if kind == b'T' {
            right[i] = sc.next_byte().unwrap() as u32;
            lens[i] = 1;
        } else {
            let a = sc.next_u64().unwrap() as usize;
            let b = sc.next_u64().unwrap() as usize;
            let la = lens[a];
            left[i] = a as u32;
            right[i] = b as u32;
            llen[i] = la;
            lens[i] = la.saturating_add(lens[b]).min(CAP);
        }
    }

    let q = sc.next_u64().unwrap() as usize;
    let mut out = Vec::with_capacity(q + 1);

    for _ in 0..q {
        let mut p = sc.next_u64().unwrap();
        let mut cur = r;
        loop {
            let ll = llen[cur];
            if ll == 0 {
                out.push(right[cur] as u8);
                break;
            }
            if p <= ll {
                cur = left[cur] as usize;
            } else {
                p -= ll;
                cur = right[cur] as usize;
            }
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
