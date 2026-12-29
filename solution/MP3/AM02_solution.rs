use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_first_byte(&mut self) -> u8 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let first = b[p];
        while p < len && b[p] > b' ' {
            p += 1;
        }
        self.pos = p;
        first
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let neg = p < len && b[p] == b'-';
        if neg {
            p += 1;
        }
        let mut val: i64 = 0;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as i64;
            p += 1;
        }
        self.pos = p;
        if neg { -val } else { val }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let inv = sc.next_first_byte() == b'I';
    let b_cnt = sc.next_i64() as usize;

    let mut c = [0i64; 8];
    let mut s = [0i64; 8];
    for i in 0..8 {
        c[i] = sc.next_i64();
        let si = sc.next_i64();
        s[i] = if inv { -si } else { si };
    }

    let total_lines = 18 * b_cnt;
    let mut v = Vec::with_capacity(total_lines);
    let mut total_e_before: i64 = 0;
    for _ in 0..total_lines {
        let val = sc.next_i64();
        total_e_before += val * val;
        v.push(val);
    }

    let mut best_b: usize = 0;
    let mut best_delta: i64 = -1;
    let mut total_e_diff: i64 = 0;

    for b in 0..b_cnt - 1 {
        let base = b * 18;
        let nxt = base + 18;
        let mut el_b: i64 = 0;
        let mut el_a: i64 = 0;
        let mut eh_diff: i64 = 0;
        for i in 0..8 {
            let xl = v[base + 17 - i];
            let xh = v[nxt + i];
            let ci = c[i];
            let si = s[i];
            let nl = (ci * xl - si * xh + 8192) >> 14;
            let nh = (si * xl + ci * xh + 8192) >> 14;
            el_b += xl * xl;
            el_a += nl * nl;
            eh_diff += nh * nh - xh * xh;
        }
        let dl = el_a - el_b;
        let delta = dl.abs();
        if delta > best_delta {
            best_delta = delta;
            best_b = b;
        }
        total_e_diff += dl + eh_diff;
    }

    let off = best_b * 18;
    let mut row = [0i64; 18];
    row.copy_from_slice(&v[off..off + 18]);
    if best_b > 0 {
        let prev = off - 18;
        for i in 0..8 {
            row[i] = (s[i] * v[prev + 17 - i] + c[i] * row[i] + 8192) >> 14;
        }
    }
    let nxt = off + 18;
    for i in 0..8 {
        row[17 - i] = (c[i] * row[17 - i] - s[i] * v[nxt + i] + 8192) >> 14;
    }

    let mut out = String::with_capacity(256);
    let _ = writeln!(out, "{} {}", best_b, best_delta);
    let _ = writeln!(out, "{} {}", total_e_before, total_e_before + total_e_diff);
    for (i, &val) in row.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", val);
    }
    out.push('\n');

    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
