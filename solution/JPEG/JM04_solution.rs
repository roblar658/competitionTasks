use std::cmp::Reverse;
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
    fn next_i32(&mut self) -> i32 {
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
        let mut v = 0i32;
        while i < n && b[i] > b' ' {
            v = v * 10 + (b[i] - b'0') as i32;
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

    let n = sc.next_i32() as usize;
    let q2 = sc.next_i32();
    let q_max = sc.next_i32();

    let stdout = io::stdout();
    let mut handle = stdout.lock();

    if q_max <= q2 {
        handle.write_all(b"SINGLE\n").unwrap();
        return;
    }

    let mut present = [false; 2001];
    let mut lo = i32::MAX;
    let mut hi = i32::MIN;
    for _ in 0..n {
        let z = sc.next_i32();
        if z < lo {
            lo = z;
        }
        if z > hi {
            hi = z;
        }
        present[z.unsigned_abs() as usize] = true;
    }

    let span = hi - lo + 1;
    if span <= 1 {
        handle.write_all(b"SINGLE\n").unwrap();
        return;
    }

    let h = q2 >> 1;
    let off = q2 - 1 - h;
    let lom1 = lo - 1;
    let hi_neg = hi < 0;
    let lo_neg = lom1 < 0;
    let hi_num = if hi_neg { (-hi - 1) * q2 + off } else { hi * q2 + off };
    let lo_num = if lo_neg { (-lom1 - 1) * q2 + off } else { lom1 * q2 + off };

    let mut cands: Vec<(i32, Reverse<i32>)> = Vec::with_capacity((q_max - q2) as usize);
    for q1 in (q2 + 1)..=q_max {
        let i_hi = if hi_neg { -(hi_num / q1 + 1) } else { hi_num / q1 };
        let i_lo = if lo_neg { -(lo_num / q1 + 1) } else { lo_num / q1 };
        let cov = i_hi - i_lo;
        if cov < span {
            cands.push((cov, Reverse(q1)));
        }
    }

    if cands.is_empty() {
        handle.write_all(b"SINGLE\n").unwrap();
        return;
    }

    cands.sort_unstable();

    let mut rz: Vec<i32> = Vec::with_capacity(2000);
    for (z, &seen) in present.iter().enumerate().skip(1) {
        if seen {
            rz.push(z as i32 * q2 + off);
        }
    }

    for (cov, Reverse(q1)) in cands {
        let mut ok = true;
        for &x in &rz {
            if x % q1 >= q2 {
                ok = false;
                break;
            }
        }
        if ok {
            let out = format!("{} {} {}\n", q1, cov, span - cov);
            handle.write_all(out.as_bytes()).unwrap();
            return;
        }
    }

    handle.write_all(b"SINGLE\n").unwrap();
}
