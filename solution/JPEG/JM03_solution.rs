use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.buf;
        let n = b.len();
        let mut i = self.pos;
        while i < n && b[i] <= b' ' {
            i += 1;
        }
        let mut neg = false;
        if i < n && b[i] == b'-' {
            neg = true;
            i += 1;
        }
        let mut v = 0i64;
        while i < n && b[i] > b' ' {
            v = v * 10 + (b[i] - b'0') as i64;
            i += 1;
        }
        self.pos = i;
        if neg { -v } else { v }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let n = sc.next_i64() as usize;
    let q = sc.next_i64() as usize;
    let w = sc.next_i64();

    let mut l_tab = [0i64; 12];
    for x in l_tab.iter_mut() {
        *x = sc.next_i64();
    }

    let mut rs = vec![0usize; q];
    for r in rs.iter_mut() {
        *r = sc.next_i64() as usize;
    }

    // Offset-2048 lookup table for -2046 <= d <= 2046
    let mut cost = [0i64; 4096];
    cost[2048] = l_tab[0];
    for s in 1..12usize {
        let c = l_tab[s] + s as i64;
        let lo = 1usize << (s - 1);
        let hi = (1usize << s).min(2047);
        for d in lo..hi {
            cost[2048 + d] = c;
            cost[2048 - d] = c;
        }
    }

    let mut p = vec![0i64; n + 1];
    let mut base7 = vec![0i64; n];
    let mut prev_dc: i64 = 0;
    let mut acc: i64 = 0;
    for i in 0..n {
        let dc = sc.next_i64();
        let ac = sc.next_i64();
        let c_cont = cost[(dc - prev_dc + 2048) as usize];
        let c_rst = cost[(dc + 2048) as usize];
        base7[i] = (c_rst - c_cont) - acc + 7;
        acc += c_cont + ac;
        p[i + 1] = acc;
        prev_dc = dc;
    }

    let pn = acc;
    let single_bits = (pn + 7) & !7;

    let mut best_obj = i64::MAX;
    let mut best_tie = usize::MAX;
    let mut best_r = 0usize;
    let mut best_bits = 0i64;
    let mut ans_bits = vec![0i64; q];

    for (idx, &r) in rs.iter().enumerate() {
        let (bits, obj, tie) = if r == 0 {
            (single_bits, single_bits + w * n as i64, n + 1)
        } else if r >= n {
            (single_bits, single_bits + w * r as i64, r)
        } else {
            let last_s = ((n - 1) / r) * r;
            let m1 = (last_s / r) as i64;
            let mut total = ((pn + base7[last_s]) & !7) + (m1 << 4);
            let mut s = 0usize;
            while s < last_s {
                total += (p[s + r] + base7[s]) & !7;
                s += r;
            }
            (total, total + w * r as i64, r)
        };

        ans_bits[idx] = bits;
        if obj < best_obj || (obj == best_obj && tie < best_tie) {
            best_obj = obj;
            best_tie = tie;
            best_r = r;
            best_bits = bits;
        }
    }

    let mut out = String::with_capacity(q * 10 + 48);
    let _ = writeln!(out, "{} {} {}", best_r, best_obj, best_bits);
    for (i, &b) in ans_bits.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", b);
    }
    out.push('\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
