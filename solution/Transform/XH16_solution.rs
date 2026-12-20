use std::cmp::Reverse;
use std::collections::BinaryHeap;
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

#[inline]
fn h_to_seq(h: usize, shift: u32) -> usize {
    let mut g = ((h as u32).reverse_bits() >> shift) as usize;
    g ^= g >> 8;
    g ^= g >> 4;
    g ^= g >> 2;
    g ^= g >> 1;
    g
}

fn fwht_radix4_inplace(a: &mut [i64]) {
    let n = a.len();
    let mut len = 1usize;
    while (len << 2) <= n {
        let l2 = len << 1;
        let l3 = len + l2;
        let step = len << 2;
        let mut i = 0usize;
        while i < n {
            for j in 0..len {
                let p = i + j;
                let x0 = a[p];
                let x1 = a[p + len];
                let x2 = a[p + l2];
                let x3 = a[p + l3];
                let t0 = x0 + x1;
                let t1 = x0 - x1;
                let t2 = x2 + x3;
                let t3 = x2 - x3;
                a[p] = t0 + t2;
                a[p + len] = t1 + t3;
                a[p + l2] = t0 - t2;
                a[p + l3] = t1 - t3;
            }
            i += step;
        }
        len = step;
    }
    if len < n {
        let step = len << 1;
        let mut i = 0usize;
        while i < n {
            for j in 0..len {
                let p = i + j;
                let u = a[p];
                let v = a[p + len];
                a[p] = u + v;
                a[p + len] = u - v;
            }
            i += step;
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }

    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let k_top = sc.next_i64() as usize;
    let mut a = Vec::with_capacity(n);
    let mut sum_sq: i128 = 0;
    for _ in 0..n {
        let v = sc.next_i64();
        sum_sq += (v as i128) * (v as i128);
        a.push(v);
    }

    let energy: i128 = (n as i128) * sum_sq;
    fwht_radix4_inplace(&mut a);

    let bits = n.trailing_zeros();
    let shift = 32 - bits;

    // Max-heap holding worst of top-K at root: (Reverse(abs_val), seq_idx)
    let mut heap: BinaryHeap<(Reverse<i64>, usize)> = BinaryHeap::with_capacity(k_top + 1);
    for (h, &v) in a.iter().enumerate() {
        let av = v.abs();
        if heap.len() < k_top {
            heap.push((Reverse(av), h_to_seq(h, shift)));
        } else if let Some(&(Reverse(min_av), max_s)) = heap.peek() {
            if av > min_av {
                heap.pop();
                heap.push((Reverse(av), h_to_seq(h, shift)));
            } else if av == min_av {
                let s = h_to_seq(h, shift);
                if s < max_s {
                    heap.pop();
                    heap.push((Reverse(av), s));
                }
            }
        }
    }

    let mut best: Vec<(i64, usize)> = heap.into_iter().map(|(Reverse(av), s)| (av, s)).collect();
    best.sort_unstable_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.cmp(&y.1)));

    let mut out = String::with_capacity(64 + k_top * 6);
    let _ = writeln!(out, "{}", energy);
    for (i, &(_, s)) in best.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", s);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
