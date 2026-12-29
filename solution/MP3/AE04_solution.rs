use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

const C16: u128 = 10_000_000_000_000_000u128;

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline(always)]
    fn next_signed(&mut self) -> (bool, u64) {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let neg = if p < len && b[p] == b'-' {
            p += 1;
            true
        } else {
            false
        };
        let mut val = 0u64;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as u64;
            p += 1;
        }
        self.pos = p;
        (neg, val)
    }

    #[inline(always)]
    fn next_abs_u64(&mut self) -> u64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        if p < len && b[p] == b'-' {
            p += 1;
        }
        let mut val = 0u64;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as u64;
            p += 1;
        }
        self.pos = p;
        val
    }
}

#[inline(always)]
fn lhs_for(q: u32, s3: u128) -> u128 {
    let a = 10000u128 * (q as u128) - 4054u128;
    let a2 = a * a;
    a2 * a2 * s3
}

fn exact_threshold(q: u32, s: u64) -> u64 {
    let s3 = (s as u128).pow(3);
    let lhs = lhs_for(q, s3);
    let mut t = ((s as f64) * ((q as f64 - 0.4054).powf(4.0 / 3.0))) as u64;
    while t > 0 {
        let tm1 = (t - 1) as u128;
        if C16 * tm1 * tm1 * tm1 >= lhs {
            t -= 1;
        } else {
            break;
        }
    }
    loop {
        let tu = t as u128;
        if C16 * tu * tu * tu < lhs {
            t += 1;
        } else {
            break;
        }
    }
    t
}

#[cold]
fn exact_refine(mut q: u32, x: u64, s3: u128) -> u32 {
    let xu = x as u128;
    let rhs = C16 * xu * xu * xu;
    while q < 8191 && lhs_for(q + 1, s3) <= rhs {
        q += 1;
    }
    while q > 0 && lhs_for(q, s3) > rhs {
        q -= 1;
    }
    q
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let n = sc.next_abs_u64() as usize;
    let s = sc.next_abs_u64();
    let s3 = (s as u128).pow(3);
    let inv_s34 = (s as f64).powf(-0.75);

    let t1 = exact_threshold(1, s);
    let t16 = exact_threshold(16, s);
    let t8191 = if s >= 7 {
        1_000_001
    } else {
        exact_threshold(8191, s)
    };

    let m = n.min(20);
    let mut preview = [0i32; 20];
    let mut sum_q = 0u64;
    let mut cnt_lin = 0u64;
    let mut cnt_clip = 0u64;
    let mut max_q = 0u32;

    for i in 0..m {
        let (neg, x) = sc.next_signed();
        let q = if x < t1 {
            0u32
        } else if x >= t8191 {
            cnt_lin += 1;
            cnt_clip += 1;
            8191u32
        } else {
            let xf = x as f64;
            let s1 = xf.sqrt();
            let val = s1 * s1.sqrt() * inv_s34 + 0.4054;
            let mut qi = val as u32;
            let frac = val - (qi as f64);
            if frac < 1e-5 || frac > 1.0 - 1e-5 {
                qi = exact_refine(qi, x, s3);
            }
            if x >= t16 {
                cnt_lin += 1;
            }
            qi
        };
        sum_q += q as u64;
        if q > max_q {
            max_q = q;
        }
        preview[i] = if neg && q > 0 { -(q as i32) } else { q as i32 };
    }

    for _ in m..n {
        let x = sc.next_abs_u64();
        if x < t1 {
            continue;
        }
        if x >= t8191 {
            sum_q += 8191;
            cnt_lin += 1;
            cnt_clip += 1;
            max_q = 8191;
            continue;
        }
        let xf = x as f64;
        let s1 = xf.sqrt();
        let val = s1 * s1.sqrt() * inv_s34 + 0.4054;
        let mut q = val as u32;
        let frac = val - (q as f64);
        if frac < 1e-5 || frac > 1.0 - 1e-5 {
            q = exact_refine(q, x, s3);
        }
        sum_q += q as u64;
        if x >= t16 {
            cnt_lin += 1;
        }
        if q > max_q {
            max_q = q;
        }
    }

    let mut out = String::with_capacity(200);
    let _ = writeln!(out, "{} {} {} {}", sum_q, cnt_lin, cnt_clip, max_q);
    for (idx, &v) in preview[..m].iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    io::stdout().write_all(out.as_bytes()).unwrap();
}
