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

#[inline(always)]
fn rfind_byte(s: &[u8], target: u8, lo: usize, end: usize) -> Option<usize> {
    let mut j = end;
    while j > lo {
        j -= 1;
        if s[j] == target {
            return Some(j);
        }
    }
    None
}

#[inline(always)]
fn rfind_slice(s: &[u8], needle: &[u8], lo: usize, end: usize) -> Option<usize> {
    let m = needle.len();
    if end < lo + m {
        return None;
    }
    let first = needle[0];
    let last = needle[m - 1];
    let mut j = end - m + 1;
    while j > lo {
        j -= 1;
        if s[j] == first && s[j + m - 1] == last && &s[j..j + m] == needle {
            return Some(j);
        }
    }
    None
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(w) = sc.next_usize() else { return };
    let q = sc.next_usize().unwrap();
    let s = sc.next_token();
    let n = s.len();

    let mut out = Vec::with_capacity(q * 12);
    for _ in 0..q {
        let p = sc.next_usize().unwrap();
        if p == 0 {
            out.extend_from_slice(b"0 0\n");
            continue;
        }
        let lo = p.saturating_sub(w);
        let Some(mut j) = rfind_byte(s, s[p], lo, p) else {
            out.extend_from_slice(b"0 0\n");
            continue;
        };
        let max_l = n - p;
        let mut best_l = 0usize;
        let mut best_j;
        loop {
            let mut l = best_l + 1;
            if &s[j + l..j + max_l] == &s[p + l..n] {
                best_l = max_l;
                best_j = j;
                break;
            }
            while l + 32 <= max_l && s[j + l..j + l + 32] == s[p + l..p + l + 32] {
                l += 32;
            }
            while l < max_l && s[j + l] == s[p + l] {
                l += 1;
            }
            best_l = l;
            best_j = j;
            if best_l == max_l || j == lo {
                break;
            }
            match rfind_slice(s, &s[p..p + best_l + 1], lo, j + best_l) {
                Some(nj) => j = nj,
                None => break,
            }
        }
        push_usize(&mut out, p - best_j);
        out.push(b' ');
        push_usize(&mut out, best_l);
        out.push(b'\n');
    }
    io::stdout().lock().write_all(&out).unwrap();
}
