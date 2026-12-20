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
    let Some(d) = sc.next_usize() else { return };

    let mut next: Vec<[u32; 26]> = Vec::with_capacity(d * 8 + 1);
    let mut tok: Vec<u16> = Vec::with_capacity(d * 8 + 1);
    next.push([0u32; 26]);
    tok.push(0u16);

    for id in 1..=d {
        let w = sc.next_token();
        let mut u = 0usize;
        for &b in w {
            let ci = (b - b'A') as usize;
            let nxt = next[u][ci];
            if nxt == 0 {
                let new_id = next.len() as u32;
                next[u][ci] = new_id;
                next.push([0u32; 26]);
                tok.push(0u16);
                u = new_id as usize;
            } else {
                u = nxt as usize;
            }
        }
        tok[u] = id as u16;
    }

    let s = sc.next_token();
    let n = s.len();
    let mut body = Vec::with_capacity(n * 2);
    let mut subs = 0usize;
    let mut i = 0usize;

    while i < n {
        let mut u = next[0][(s[i] - b'A') as usize] as usize;
        if u == 0 {
            let mut j = i + 1;
            while j < n && next[0][(s[j] - b'A') as usize] == 0 {
                j += 1;
            }
            body.extend_from_slice(&s[i..j]);
            i = j;
            continue;
        }
        let mut best_id = tok[u];
        let mut best_end = if best_id != 0 { i + 1 } else { 0 };
        let mut j = i + 1;
        while j < n {
            let nxt = next[u][(s[j] - b'A') as usize] as usize;
            if nxt == 0 {
                break;
            }
            u = nxt;
            j += 1;
            let t = tok[u];
            if t != 0 {
                best_id = t;
                best_end = j;
            }
        }
        if best_id != 0 {
            body.push(b'[');
            push_usize(&mut body, best_id as usize);
            body.push(b']');
            subs += 1;
            i = best_end;
        } else {
            body.push(s[i]);
            i += 1;
        }
    }

    let mut out = Vec::with_capacity(body.len() + 24);
    push_usize(&mut out, subs);
    out.push(b'\n');
    out.extend_from_slice(&body);
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
