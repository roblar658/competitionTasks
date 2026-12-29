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
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let mut val: i64 = 0;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as i64;
            p += 1;
        }
        self.pos = p;
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let t_cnt = sc.next_i64() as usize;
    let s = sc.next_i64();
    let r_max = sc.next_i64();

    let mut res: i64 = 0;
    let mut starved: i64 = 0;
    let mut total_deficit: i64 = 0;
    let mut total_wasted: i64 = 0;
    let mut max_res: i64 = 0;
    let mut sum_mdb: i64 = 0;
    let mut xor_hash: u64 = 0;

    let head_n = t_cnt.min(20);
    let mut mdb_head = [0i64; 20];

    for t in 0..t_cnt {
        let d = sc.next_i64();
        let m = sc.next_i64();
        if t < 20 {
            mdb_head[t] = res;
        }
        sum_mdb += res;
        let avail = res + s;
        let alloc = if avail < d {
            if avail < m {
                starved += 1;
                total_deficit += m - avail;
            }
            res = 0;
            avail
        } else {
            let rem = avail - d;
            if rem > r_max {
                total_wasted += rem - r_max;
                res = r_max;
                max_res = r_max;
            } else {
                res = rem;
                if rem > max_res {
                    max_res = rem;
                }
            }
            d
        };
        xor_hash ^= (alloc as u64) * ((t + 1) as u64);
    }

    let mut out = String::with_capacity(256);
    let _ = writeln!(
        out,
        "{} {} {} {} {}",
        starved, total_deficit, total_wasted, max_res, res
    );
    let _ = writeln!(out, "{} {}", sum_mdb, xor_hash);
    for (i, &val) in mdb_head[..head_n].iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", val);
    }
    out.push('\n');

    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
