use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut v = 0i64;
        while self.pos < len {
            let b = self.buf[self.pos];
            if b <= b' ' {
                break;
            }
            v = v * 10 + (b - b'0') as i64;
            self.pos += 1;
        }
        v
    }
}

#[inline]
fn clean_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let k = sc.next_i64() as usize;
    let mut tot_a: i128 = 0;
    let mut tot_b: i128 = 0;
    let mut tot_c: i128 = 0;
    let mut tot_d: i128 = 0;
    let mut mh_num = 0.0f64;
    let mut mh_den = 0.0f64;
    let mut pos = 0usize;
    let mut neg = 0usize;
    let mut min_rd = 2.0f64;
    let mut max_rd = -2.0f64;

    for _ in 0..k {
        let a = sc.next_i64();
        let b = sc.next_i64();
        let c = sc.next_i64();
        let d = sc.next_i64();

        tot_a += a as i128;
        tot_b += b as i128;
        tot_c += c as i128;
        tot_d += d as i128;

        let na = a + b;
        let nb = c + d;
        let inv_n = 1.0 / ((na + nb) as f64);
        let ad = a * d;
        let bc = b * c;
        mh_num += (ad as f64) * inv_n;
        mh_den += (bc as f64) * inv_n;

        let diff = ad - bc;
        if diff > 0 {
            pos += 1;
        } else if diff < 0 {
            neg += 1;
        }

        let rd = (diff as f64) / ((na * nb) as f64);
        if rd < min_rd {
            min_rd = rd;
        }
        if rd > max_rd {
            max_rd = rd;
        }
    }

    let pool_diff = tot_a * tot_d - tot_b * tot_c;
    let rd_pool = clean_zero((pool_diff as f64) / (((tot_a + tot_b) * (tot_c + tot_d)) as f64));
    let min_rd = clean_zero(min_rd);
    let max_rd = clean_zero(max_rd);
    let paradox = (pos == k && pool_diff < 0) || (neg == k && pool_diff > 0);
    let or_mh = mh_num / mh_den;

    let label = if paradox { "PARADOX" } else { "CONSISTENT" };
    let out = format!(
        "{}\n{:.4} {:.4} {:.4}\n{:.4} {} {}\n",
        label, rd_pool, min_rd, max_rd, or_mh, pos, neg
    );
    io::stdout().write_all(out.as_bytes()).unwrap();
}
