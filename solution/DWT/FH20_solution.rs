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
    block: &[i64],
    m: usize,
    depth: usize,
    max_d: usize,
    lam: i128,
    scratch: &mut [[Vec<i64>; 4]],
) -> (i128, usize, usize) {
    let three_lam = lam * 3;
    let four_lam = lam * 4;

    if m == 2 {
        let (a, b, u, v) = (block[0], block[1], block[2], block[3]);
        let l1 = (a as i128).abs() + (b as i128).abs() + (u as i128).abs() + (v as i128).abs();
        let leaf_cost = l1 + lam;
        if depth == max_d || l1 <= three_lam {
            return (leaf_cost, 1, depth);
        }
        let s0 = (a + b) >> 1;
        let d0 = a - b;
        let s1 = (u + v) >> 1;
        let d1 = u - v;
        let sc = (((s0 + s1) >> 1) as i128).abs()
            + (((d0 + d1) >> 1) as i128).abs()
            + ((s0 - s1) as i128).abs()
            + ((d0 - d1) as i128).abs()
            + four_lam;
        if sc < leaf_cost {
            return (sc, 4, depth + 1);
        }
        return (leaf_cost, 1, depth);
    }

    let mut l1 = 0i128;
    for &x in block {
        l1 += (x as i128).abs();
    }
    let leaf_cost = l1 + lam;
    if depth == max_d || l1 <= three_lam {
        return (leaf_cost, 1, depth);
    }

    let half = m >> 1;
    let step = m << 1;
    let end = m * m;

    if depth + 1 == max_d {
        let limit = l1 - three_lam;
        let mut sn = 0i128;
        let mut r = 0;
        while r < end {
            let r1 = r + m;
            let mut c = 0;
            while c < m {
                let a = block[r + c];
                let b = block[r + c + 1];
                let u = block[r1 + c];
                let v = block[r1 + c + 1];
                let s0 = (a + b) >> 1;
                let d0 = a - b;
                let s1 = (u + v) >> 1;
                let d1 = u - v;
                sn += (((s0 + s1) >> 1) as i128).abs()
                    + (((d0 + d1) >> 1) as i128).abs()
                    + ((s0 - s1) as i128).abs()
                    + ((d0 - d1) as i128).abs();
                c += 2;
            }
            if sn >= limit {
                return (leaf_cost, 1, depth);
            }
            r += step;
        }
        return (sn + four_lam, 4, max_d);
    }

    let (quads, rest) = scratch.split_first_mut().unwrap();
    let q_len = half * half;
    let mut idx = 0usize;
    let mut r = 0;
    while r < end {
        let r1 = r + m;
        let mut c = 0;
        while c < m {
            let a = block[r + c];
            let b = block[r + c + 1];
            let u = block[r1 + c];
            let v = block[r1 + c + 1];
            let s0 = (a + b) >> 1;
            let d0 = a - b;
            let s1 = (u + v) >> 1;
            let d1 = u - v;
            quads[0][idx] = (s0 + s1) >> 1;
            quads[1][idx] = (d0 + d1) >> 1;
            quads[2][idx] = s0 - s1;
            quads[3][idx] = d0 - d1;
            idx += 1;
            c += 2;
        }
        r += step;
    }

    let mut split_cost = 0i128;
    let mut split_leaves = 0usize;
    let mut split_max_d = depth;
    let mut rem_lam = three_lam;
    for q in 0..4 {
        let (cc, cl, cd) = dp(&quads[q][..q_len], half, depth + 1, max_d, lam, rest);
        split_cost += cc;
        if split_cost + rem_lam >= leaf_cost {
            return (leaf_cost, 1, depth);
        }
        rem_lam -= lam;
        split_leaves += cl;
        if cd > split_max_d {
            split_max_d = cd;
        }
    }
    (split_cost, split_leaves, split_max_d)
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
    let mut mat = Vec::with_capacity(n * n);
    for _ in 0..(n * n) {
        mat.push(sc.next_i64());
    }

    let mut scratch: Vec<[Vec<i64>; 4]> = Vec::with_capacity(max_d + 1);
    let mut h = n >> 1;
    for _ in 0..=max_d {
        let q_len = (h * h).max(1);
        scratch.push([
            vec![0i64; q_len],
            vec![0i64; q_len],
            vec![0i64; q_len],
            vec![0i64; q_len],
        ]);
        h >>= 1;
    }

    let (cost, leaves, max_leaf_d) = dp(&mat, n, 0, max_d, lam, &mut scratch);
    println!("{} {} {}", cost, leaves, max_leaf_d);
}
