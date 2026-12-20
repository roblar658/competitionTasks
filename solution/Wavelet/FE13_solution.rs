use std::io::{self, Read, Write};

struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(b: &'a [u8]) -> Self {
        Self { b, i: 0 }
    }
    #[inline]
    fn skip_ws(&mut self) {
        let b = self.b;
        let len = b.len();
        while self.i < len && b[self.i] <= b' ' {
            self.i += 1;
        }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let b = self.b;
        let len = b.len();
        let mut neg = false;
        if self.i < len && b[self.i] == b'-' {
            neg = true;
            self.i += 1;
        }
        let mut v: i64 = 0;
        while self.i < len && b[self.i] > b' ' {
            v = v * 10 + (b[self.i] - b'0') as i64;
            self.i += 1;
        }
        if neg { -v } else { v }
    }
    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_i64() as usize
    }
}

#[inline]
fn push_i64(out: &mut Vec<u8>, v: i64) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut u: u64 = if v < 0 {
        out.push(b'-');
        v.wrapping_neg() as u64
    } else {
        v as u64
    };
    let mut buf = [0u8; 20];
    let mut k = 20;
    while u > 0 {
        k -= 1;
        buf[k] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    out.extend_from_slice(&buf[k..]);
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let n = sc.next_usize();
    let m = n >> 1;

    let mut s_cur = sc.next_i64();
    let mut d_cur = sc.next_i64();
    let mut sp_out = Vec::with_capacity(m * 6 + 4);
    let mut dp_out = Vec::with_capacity(m * 6 + 4);

    if m == 1 {
        let dp0 = d_cur - s_cur;
        let sp0 = s_cur + ((dp0 + dp0 + 2) >> 2);
        push_i64(&mut sp_out, sp0);
        sp_out.push(b'\n');
        push_i64(&mut dp_out, dp0);
        dp_out.push(b'\n');
    } else {
        let mut s_next = sc.next_i64();
        let mut d_next = sc.next_i64();
        let mut dp_cur = d_cur - ((s_cur + s_next) >> 1);
        push_i64(&mut dp_out, dp_cur);
        push_i64(&mut sp_out, s_cur + ((dp_cur + dp_cur + 2) >> 2));
        let mut dp_prev = dp_cur;
        s_cur = s_next;
        d_cur = d_next;

        for _ in 2..m {
            s_next = sc.next_i64();
            d_next = sc.next_i64();
            dp_cur = d_cur - ((s_cur + s_next) >> 1);
            dp_out.push(b' ');
            push_i64(&mut dp_out, dp_cur);
            sp_out.push(b' ');
            push_i64(&mut sp_out, s_cur + ((dp_prev + dp_cur + 2) >> 2));
            dp_prev = dp_cur;
            s_cur = s_next;
            d_cur = d_next;
        }

        dp_cur = d_cur - s_cur;
        dp_out.push(b' ');
        push_i64(&mut dp_out, dp_cur);
        dp_out.push(b'\n');
        sp_out.push(b' ');
        push_i64(&mut sp_out, s_cur + ((dp_prev + dp_cur + 2) >> 2));
        sp_out.push(b'\n');
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(&sp_out).unwrap();
    lock.write_all(&dp_out).unwrap();
}
