use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline(always)]
    fn next_usize(&mut self) -> usize {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let mut val = 0usize;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as usize;
            p += 1;
        }
        self.pos = p;
        val
    }

    #[inline(always)]
    fn next_class(&mut self) -> u8 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        if p < len && b[p] == b'-' {
            p += 1;
        }
        let start = p;
        let first = b[p];
        p += 1;
        while p < len && b[p] > b' ' {
            p += 1;
        }
        self.pos = p;
        if p - start == 1 {
            if first == b'0' {
                0
            } else if first == b'1' {
                1
            } else {
                2
            }
        } else {
            2
        }
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let f_cnt = sc.next_usize();
    let m = sc.next_usize();

    let mut cls = [0u8; 576];
    let mut out = String::with_capacity(f_cnt * 24 + 48);

    let mut tot_bv = 0usize;
    let mut tot_c1 = 0usize;
    let mut tot_rz = 0usize;
    let mut tot_sbv = 0usize;
    let mut tot_sc1 = 0usize;

    for _ in 0..f_cnt {
        let mut last_nz: i32 = -1;
        let mut last_big: i32 = -1;
        let mut total_nz = 0usize;

        for i in 0..m {
            let c = sc.next_class();
            cls[i] = c;
            if c != 0 {
                total_nz += 1;
                last_nz = i as i32;
                if c == 2 {
                    last_big = i as i32;
                }
            }
        }

        let tz = (m as i32 - 1 - last_nz) as usize;
        let rzero = tz & !1;
        let active = m - rzero;
        let count1 = ((active as i32 - 1 - last_big) as usize) >> 2;
        let bv2 = active - (count1 << 2);
        let big_values = bv2 >> 1;

        let (sbv, sc1) = if bv2 == 0 {
            (0, total_nz)
        } else if count1 == 0 {
            (total_nz, 0)
        } else if bv2 <= active - bv2 {
            let mut s = 0usize;
            for &c in &cls[..bv2] {
                s += (c != 0) as usize;
            }
            (s, total_nz - s)
        } else {
            let mut s = 0usize;
            for &c in &cls[bv2..active] {
                s += (c != 0) as usize;
            }
            (total_nz - s, s)
        };

        tot_bv += big_values;
        tot_c1 += count1;
        tot_rz += rzero;
        tot_sbv += sbv;
        tot_sc1 += sc1;
        let _ = writeln!(out, "{} {} {} {} {}", big_values, count1, rzero, sbv, sc1);
    }

    let _ = writeln!(
        out,
        "{} {} {} {} {}",
        tot_bv, tot_c1, tot_rz, tot_sbv, tot_sc1
    );
    io::stdout().write_all(out.as_bytes()).unwrap();
}
