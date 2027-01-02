use std::fmt::Write as FmtWrite;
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
    fn skip_ws(&mut self) {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let len = self.buf.len();
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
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
        if neg { -v } else { v }
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        self.skip_ws();
        let start = self.pos;
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        let s = unsafe { std::str::from_utf8_unchecked(&self.buf[start..self.pos]) };
        s.parse::<f64>().unwrap()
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

    let n1 = sc.next_i64() as usize;
    let n2 = sc.next_i64() as usize;
    let q = sc.next_i64() as usize;
    let t_crit = sc.next_f64();

    let x0 = sc.next_i64();
    let mr = n1 - 1;
    let mut x_rest = Vec::with_capacity(mr);
    let mut sum_r: i128 = 0;
    let mut sum_sq_r: i128 = 0;
    for _ in 0..mr {
        let v = sc.next_i64();
        x_rest.push(v);
        let v128 = v as i128;
        sum_r += v128;
        sum_sq_r += v128 * v128;
    }

    let mut y = Vec::with_capacity(n2);
    let mut sum_y: i128 = 0;
    let mut sum_sq_y: i128 = 0;
    for _ in 0..n2 {
        let v = sc.next_i64();
        y.push(v);
        let v128 = v as i128;
        sum_y += v128;
        sum_sq_y += v128 * v128;
    }

    let mut ms = Vec::with_capacity(q);
    for _ in 0..q {
        ms.push(sc.next_i64());
    }

    let mr_f = mr as f64;
    let n1_f = n1 as f64;
    let n2_f = n2 as f64;
    let xr_bar = (sum_r as f64) / mr_f;
    let y_bar = (sum_y as f64) / n2_f;

    let ss_r = ((mr as i128) * sum_sq_r - sum_r * sum_r) as f64 / mr_f;
    let ss_y = ((n2 as i128) * sum_sq_y - sum_y * sum_y) as f64 / n2_f;
    let ss0 = ss_r + ss_y;

    let df_f = (n1 + n2 - 2) as f64;
    let tot_f = (n1 + n2) as f64;
    let c1 = (df_f * n2_f) / (n1_f * tot_f);
    let c2 = mr_f / n1_f;
    let scale = c1.sqrt();
    let n1_d0 = n1_f * (xr_bar - y_bar);

    let d0_clean = (x0 as f64) - xr_bar;
    let t_clean = clean_zero(scale * (n1_d0 + d0_clean) / (ss0 + c2 * d0_clean * d0_clean).sqrt());

    let t_crit_sq = t_crit * t_crit;
    let t_inf_sq = (df_f * n2_f) / (mr_f * tot_f);

    // Sort X_rest and Y for O(n1 + n2) two-pointer merge
    x_rest.sort_unstable();
    y.sort_unstable();

    let mut u_rest: u64 = 0;
    let mut j_lt = 0usize;
    let mut j_le = 0usize;
    for &x in &x_rest {
        while j_lt < n2 && y[j_lt] < x {
            j_lt += 1;
        }
        if j_le < j_lt {
            j_le = j_lt;
        }
        while j_le < n2 && y[j_le] <= x {
            j_le += 1;
        }
        u_rest += (j_lt + j_le) as u64;
    }

    let u_clean = u_rest
        + (y.partition_point(|&v| v < x0) + y.partition_point(|&v| v <= x0)) as u64;

    let mut out = String::with_capacity(q * 28 + 96);
    if t_crit_sq > t_inf_sq {
        let a_coef = c2 * t_crit_sq - c1;
        let h = c1 * n1_d0;
        let c_coef = t_crit_sq * ss0 - c1 * n1_d0 * n1_d0;
        let disc = (h * h - a_coef * c_coef).max(0.0);
        let sdisc = disc.sqrt();
        let delta_star = if h >= 0.0 {
            (h + sdisc) / a_coef
        } else {
            -c_coef / (-h + sdisc)
        };
        let m_star = clean_zero(xr_bar + delta_star);
        writeln!(out, "{:.4} {} {:.4}", t_clean, u_clean, m_star).unwrap();
    } else {
        writeln!(out, "{:.4} {} NONE", t_clean, u_clean).unwrap();
    }

    let mut flipped = 0usize;
    let mut inv_u = 0usize;
    for &mq in &ms {
        let delta = (mq as f64) - xr_bar;
        let t_q = clean_zero(scale * (n1_d0 + delta) / (ss0 + c2 * delta * delta).sqrt());
        let u_q = u_rest
            + (y.partition_point(|&v| v < mq) + y.partition_point(|&v| v <= mq)) as u64;
        if u_q == u_clean {
            inv_u += 1;
        }
        if t_q > t_crit || t_q < -t_crit {
            writeln!(out, "{:.4} {} REJECT", t_q, u_q).unwrap();
        } else {
            flipped += 1;
            writeln!(out, "{:.4} {} KEEP", t_q, u_q).unwrap();
        }
    }

    writeln!(out, "{} {}", flipped, inv_u).unwrap();
    io::stdout().write_all(out.as_bytes()).unwrap();
}
