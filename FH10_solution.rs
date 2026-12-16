use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

#[inline]
fn dwt_1d(input: &[i32], out: &mut [i32], s: &mut [i32], d: &mut [i32]) {
    let m = input.len();
    let m_s = (m + 1) >> 1;
    let m_d = m >> 1;

    for i in 0..m_d {
        s[i] = input[2 * i];
        d[i] = input[2 * i + 1];
    }
    if m & 1 == 1 {
        s[m_d] = input[2 * m_d];
    }

    // Predict-trin (uden forgreninger i løkken)
    for i in 0..m_d.saturating_sub(1) {
        d[i] -= (s[i] + s[i + 1]) >> 1;
    }
    if m & 1 == 1 {
        d[m_d - 1] -= (s[m_d - 1] + s[m_d]) >> 1;
    } else {
        d[m_d - 1] -= s[m_s - 1];
    }

    // Update-trin (randtilfælde trukket ud)
    s[0] += (d[0] + 1) >> 1;
    if m & 1 == 1 {
        for i in 1..m_d {
            s[i] += (d[i - 1] + d[i] + 2) >> 2;
        }
        s[m_s - 1] += (d[m_d - 1] + 1) >> 1;
    } else {
        for i in 1..m_s {
            s[i] += (d[i - 1] + d[i] + 2) >> 2;
        }
    }

    out[..m_s].copy_from_slice(&s[..m_s]);
    out[m_s..m].copy_from_slice(&d[..m_d]);
}

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i32(&mut self) -> Option<i32> {
        while self.pos < self.buf.len() && self.buf[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut sign = 1;
        if self.buf[self.pos] == b'-' {
            sign = -1;
            self.pos += 1;
        } else if self.buf[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut val = 0i32;
        while self.pos < self.buf.len() && self.buf[self.pos].is_ascii_digit() {
            val = val * 10 + (self.buf[self.pos] - b'0') as i32;
            self.pos += 1;
        }
        Some(val * sign)
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let r_tot = match sc.next_i32() {
        Some(v) => v as usize,
        None => return,
    };
    let c_tot = sc.next_i32().unwrap() as usize;
    let levels = sc.next_i32().unwrap() as usize;

    let mut mat = vec![0i32; r_tot * c_tot];
    for x in &mut mat {
        *x = sc.next_i32().unwrap();
    }

    let max_dim = r_tot.max(c_tot);
    let mut s = vec![0i32; (max_dim + 1) / 2 + 1];
    let mut d = vec![0i32; max_dim / 2 + 1];
    let mut row_buf = vec![0i32; c_tot];
    let mut col_in = vec![0i32; r_tot];
    let mut col_out = vec![0i32; r_tot];

    let mut r = r_tot;
    let mut c = c_tot;

    for _ in 0..levels {
        if r < 2 && c < 2 {
            break;
        }
        if c >= 2 {
            for i in 0..r {
                let row = &mut mat[i * c_tot..i * c_tot + c];
                row_buf[..c].copy_from_slice(row);
                dwt_1d(&row_buf[..c], row, &mut s, &mut d);
            }
        }
        if r >= 2 {
            for j in 0..c {
                for i in 0..r {
                    col_in[i] = mat[i * c_tot + j];
                }
                dwt_1d(&col_in[..r], &mut col_out[..r], &mut s, &mut d);
                for i in 0..r {
                    mat[i * c_tot + j] = col_out[i];
                }
            }
        }
        r = (r + 1) >> 1;
        c = (c + 1) >> 1;
    }

    let mut out = String::with_capacity(r_tot * c_tot * 5);
    for i in 0..r_tot {
        let row = &mat[i * c_tot..(i + 1) * c_tot];
        for (j, &val) in row.iter().enumerate() {
            if j > 0 {
                out.push(' ');
            }
            let _ = write!(out, "{val}");
        }
        out.push('\n');
    }

    io::stdout().write_all(out.as_bytes()).unwrap();
}
