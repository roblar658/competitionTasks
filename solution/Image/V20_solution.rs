use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline(always)]
    fn next_i64(&mut self) -> Option<i64> {
        let n = self.buf.len();
        while self.pos < n && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= n {
            return None;
        }
        let mut x = 0i64;
        while self.pos < n && self.buf[self.pos] > b' ' {
            x = x * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(x)
    }
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 18);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let Some(h_v) = sc.next_i64() else { return };
    let h = h_v as usize;
    let w = sc.next_i64().unwrap() as usize;
    let t_pen = sc.next_i64().unwrap();

    let mut pix = Vec::with_capacity(h * w);
    for _ in 0..(h * w) {
        pix.push(sc.next_i64().unwrap() as i32);
    }

    // 1D 256-entry residual cost LUT + single-pass row loop + abs-free Paeth (matching Python winner V20 cand#3)
    let mut cost_lut = [0i64; 256];
    for i in 0..256 {
        cost_lut[i] = if i <= 128 { i as i64 } else { (256 - i) as i64 };
    }

    let mut row_cost = vec![[0i64; 5]; h];

    // Row 0: b = ul = 0 => Up == None, Paeth == Sub
    {
        let mut c0 = 0i64;
        let mut c1 = 0i64;
        let mut c3 = 0i64;
        let mut a = 0i32;
        for &val in &pix[..w] {
            c0 += cost_lut[val as usize];
            c1 += cost_lut[((val - a) & 255) as usize];
            c3 += cost_lut[((val - (a >> 1)) & 255) as usize];
            a = val;
        }
        row_cost[0] = [c0, c1, c0, c3, c1];
    }

    for r in 1..h {
        let row = &pix[r * w..(r + 1) * w];
        let prev_row = &pix[(r - 1) * w..r * w];
        let mut c0 = 0i64;
        let mut c1 = 0i64;
        let mut c2 = 0i64;
        let mut c3 = 0i64;
        let mut c4 = 0i64;
        let mut a = 0i32;
        let mut ul = 0i32;
        for (&val, &b) in row.iter().zip(prev_row.iter()) {
            c0 += cost_lut[val as usize];
            c1 += cost_lut[((val - a) & 255) as usize];
            c2 += cost_lut[((val - b) & 255) as usize];
            c3 += cost_lut[((val - ((a + b) >> 1)) & 255) as usize];

            let u3 = ul * 3;
            let ab = a + b;
            let pred = if a >= b {
                if u3 <= ab + b {
                    a
                } else if u3 >= ab + a {
                    b
                } else {
                    ul
                }
            } else if u3 <= ab + a {
                b
            } else if u3 >= ab + b {
                a
            } else {
                ul
            };
            c4 += cost_lut[((val - pred) & 255) as usize];
            a = val;
            ul = b;
        }
        row_cost[r] = [c0, c1, c2, c3, c4];
    }

    // Backward DP in O(5 * H) for lexicographically smallest optimal sequence
    let mut dp = row_cost[h - 1];
    let mut next_filter = vec![[0u8; 5]; h];

    for r in (0..h - 1).rev() {
        let mut best_val = dp[0];
        let mut best_f = 0usize;
        for f in 1..5 {
            if dp[f] < best_val {
                best_val = dp[f];
                best_f = f;
            }
        }
        let switch_cost = best_val + t_pen;
        let rc = row_cost[r];
        let mut new_dp = [0i64; 5];
        let mut nf_row = [0u8; 5];
        for f in 0..5 {
            let stay = dp[f];
            if stay < switch_cost || (stay == switch_cost && f <= best_f) {
                new_dp[f] = rc[f] + stay;
                nf_row[f] = f as u8;
            } else {
                new_dp[f] = rc[f] + switch_cost;
                nf_row[f] = best_f as u8;
            }
        }
        dp = new_dp;
        next_filter[r] = nf_row;
    }

    let mut best_total = dp[0];
    let mut curr_f = 0usize;
    for f in 1..5 {
        if dp[f] < best_total {
            best_total = dp[f];
            curr_f = f;
        }
    }

    let mut out = String::with_capacity(h * 2 + 32);
    use std::fmt::Write as _;
    writeln!(out, "{best_total}").unwrap();
    out.push((b'0' + curr_f as u8) as char);
    for r in 0..h - 1 {
        curr_f = next_filter[r][curr_f] as usize;
        out.push(' ');
        out.push((b'0' + curr_f as u8) as char);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
