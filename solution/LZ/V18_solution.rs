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

    let Some(m_u) = sc.next_u64() else { return };
    let m = m_u as usize;

    let mut starts = Vec::with_capacity(m);
    let mut srcs = Vec::with_capacity(m);
    let mut periods = Vec::with_capacity(m);

    const PREF_LIM: usize = 4096;
    let mut prefix: Vec<u8> = Vec::with_capacity(PREF_LIM);
    let mut cur_len: u64 = 0;

    for _ in 0..m {
        starts.push(cur_len);
        let kind = sc.next_byte().unwrap();
        if kind == b'L' {
            let ch = sc.next_byte().unwrap();
            srcs.push(ch as u64);
            periods.push(0u64);
            if prefix.len() < PREF_LIM {
                prefix.push(ch);
            }
            cur_len += 1;
        } else {
            let src = sc.next_u64().unwrap();
            let ln = sc.next_u64().unwrap();
            srcs.push(src);
            periods.push(cur_len - src);
            if prefix.len() < PREF_LIM {
                let take = (PREF_LIM - prefix.len()).min(ln as usize);
                let src_u = src as usize;
                for k in 0..take {
                    let b = prefix[src_u + k];
                    prefix.push(b);
                }
            }
            cur_len += ln;
        }
    }

    let q = sc.next_u64().unwrap() as usize;
    let mut out = Vec::with_capacity(q + 1);

    // All-literals fast path + 4KB prefix cache + binary search (matching Python winner V18 cand#2)
    if cur_len == m as u64 {
        for _ in 0..q {
            let p = sc.next_u64().unwrap() as usize;
            out.push(srcs[p] as u8);
        }
        out.push(b'\n');
        io::stdout().lock().write_all(&out).unwrap();
        return;
    }

    let plen = prefix.len() as u64;
    for _ in 0..q {
        let mut p = sc.next_u64().unwrap();
        let ch = loop {
            if p < plen {
                break prefix[p as usize];
            }
            let j = starts.partition_point(|&st| st <= p) - 1;
            let per = periods[j];
            if per == 0 {
                break srcs[j] as u8;
            }
            p = srcs[j] + (p - starts[j]) % per;
        };
        out.push(ch);
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
