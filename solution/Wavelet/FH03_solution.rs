use std::fmt::Write;
use std::io::{self, Read};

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
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn dp(
    v: &[i64],
    depth: usize,
    max_d: usize,
    lam: i128,
    scratch: &mut [Vec<i64>],
    depths: &mut Vec<usize>,
) -> i128 {
    let m = v.len();
    if m == 2 {
        let a = v[0];
        let b = v[1];
        let l1 = (a as i128).abs() + (b as i128).abs();
        let leaf_cost = l1 + lam;
        if depth == max_d || l1 <= lam {
            depths.push(depth);
            return leaf_cost;
        }
        let s0 = (a + b) >> 1;
        let d0 = a - b;
        let sc = (s0 as i128).abs() + (d0 as i128).abs() + (lam << 1);
        if sc < leaf_cost {
            depths.push(depth + 1);
            depths.push(depth + 1);
            return sc;
        }
        depths.push(depth);
        return leaf_cost;
    }

    let mut l1 = 0i128;
    for &x in v {
        l1 += (x as i128).abs();
    }
    let leaf_cost = l1 + lam;
    if depth == max_d || l1 <= lam {
        depths.push(depth);
        return leaf_cost;
    }

    let half = m >> 1;
    if depth + 1 == max_d {
        let mut sn = 0i128;
        for i in 0..half {
            let a = v[i << 1];
            let b = v[(i << 1) | 1];
            sn += (((a + b) >> 1) as i128).abs() + ((a - b) as i128).abs();
        }
        let sc = sn + (lam << 1);
        if sc < leaf_cost {
            depths.push(max_d);
            depths.push(max_d);
            return sc;
        }
        depths.push(depth);
        return leaf_cost;
    }

    let start_len = depths.len();
    // Compute left child s into scratch[depth][0..half]
    let (cur_buf, rest) = scratch.split_first_mut().unwrap();
    for i in 0..half {
        let a = v[i << 1];
        let b = v[(i << 1) | 1];
        cur_buf[i] = (a + b) >> 1;
    }
    let lc = dp(&cur_buf[..half], depth + 1, max_d, lam, rest, depths);
    if lc + lam >= leaf_cost {
        depths.truncate(start_len);
        depths.push(depth);
        return leaf_cost;
    }

    // Compute right child d into scratch[depth][0..half]
    for i in 0..half {
        let a = v[i << 1];
        let b = v[(i << 1) | 1];
        cur_buf[i] = a - b;
    }
    let rc = dp(&cur_buf[..half], depth + 1, max_d, lam, rest, depths);
    let split_cost = lc + rc;
    if leaf_cost <= split_cost {
        depths.truncate(start_len);
        depths.push(depth);
        return leaf_cost;
    }
    split_cost
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let lam = sc.next_i64() as i128;
    let max_d = sc.next_i64() as usize;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64());
    }

    let mut scratch = Vec::with_capacity(max_d + 1);
    let mut sz = n >> 1;
    for _ in 0..=max_d {
        scratch.push(vec![0i64; sz.max(1)]);
        sz >>= 1;
    }
    let mut depths = Vec::with_capacity(n);
    let cost = dp(&x, 0, max_d, lam, &mut scratch, &mut depths);

    let mut out = String::with_capacity(depths.len() * 3 + 32);
    writeln!(out, "{} {}", cost, depths.len()).unwrap();
    for (i, &d) in depths.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write!(out, "{}", d).unwrap();
    }
    out.push('\n');
    print!("{}", out);
}
