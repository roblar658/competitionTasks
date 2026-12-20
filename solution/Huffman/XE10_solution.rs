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
    fn skip_ws(&mut self) {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn next_usize(&mut self) -> Option<usize> {
        self.skip_ws();
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut v = 0usize;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        Some(v)
    }

    #[inline(always)]
    fn next_token(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        &self.buf[start..self.pos]
    }
}

#[inline(always)]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 20;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(k) = sc.next_usize() else { return };

    let mut words: Vec<&[u8]> = Vec::with_capacity(k);
    for _ in 0..k {
        words.push(sc.next_token());
    }
    words.sort_unstable();

    let mut out = Vec::with_capacity(160);
    for pair in words.windows(2) {
        if pair[1].starts_with(pair[0]) {
            out.extend_from_slice(b"INVALID ");
            out.extend_from_slice(pair[0]);
            out.push(b' ');
            out.extend_from_slice(pair[1]);
            out.push(b'\n');
            io::stdout().lock().write_all(&out).unwrap();
            return;
        }
    }

    let mut min_l = usize::MAX;
    let mut max_l = 0usize;
    for w in &words {
        let l = w.len();
        if l < min_l {
            min_l = l;
        }
        if l > max_l {
            max_l = l;
        }
    }
    out.extend_from_slice(b"VALID ");
    push_usize(&mut out, min_l);
    out.push(b' ');
    push_usize(&mut out, max_l);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
