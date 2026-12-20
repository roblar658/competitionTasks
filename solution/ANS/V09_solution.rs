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
    let mut raw = Vec::with_capacity(1 << 18);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let Some(k) = sc.next_u64() else { return };
    let pb = sc.next_u64().unwrap() as u32;
    let n = sc.next_u64().unwrap() as usize;
    let m = 1usize << pb;
    let mask = (m - 1) as u64;

    // Flat slot lookup tables (matching Python winner V09 cand#2)
    let mut slot_sym = vec![0u8; m];
    let mut slot_freq = vec![0u64; m];
    let mut slot_bias = vec![0u64; m];
    let mut acc = 0usize;
    for _ in 0..k {
        let ch = sc.next_byte().unwrap();
        let f = sc.next_u64().unwrap() as usize;
        for j in 0..f {
            slot_sym[acc + j] = ch;
            slot_freq[acc + j] = f as u64;
            slot_bias[acc + j] = j as u64;
        }
        acc += f;
    }

    let mut x = sc.next_u64().unwrap();
    let w_cnt = sc.next_u64().unwrap() as usize;
    let mut words = Vec::with_capacity(w_cnt);
    for _ in 0..w_cnt {
        words.push(sc.next_u64().unwrap());
    }

    let mut wpos = 0usize;
    let mut out = Vec::with_capacity(n + 1);

    for _ in 0..n {
        let slot = (x & mask) as usize;
        out.push(slot_sym[slot]);
        x = slot_freq[slot] * (x >> pb) + slot_bias[slot];
        if x < 65536 {
            x = (x << 16) | words[wpos];
            wpos += 1;
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
