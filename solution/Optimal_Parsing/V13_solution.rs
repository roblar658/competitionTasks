use std::io::{self, Read};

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

#[inline(always)]
fn bit_length(x: u64) -> i64 {
    if x == 0 {
        0
    } else {
        (64 - x.leading_zeros()) as i64
    }
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 20);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let Some(n) = sc.next_i64() else { return };
    let p = sc.next_i64().unwrap();
    if n == 0 {
        println!("0");
        return;
    }

    let n_usize = n as usize;
    let mut xs = Vec::with_capacity(n_usize);
    let mut mx = 0i64;
    let mut sum_xs = 0i64;
    let mut sum_bits = 0i64;

    for _ in 0..n_usize {
        let x = sc.next_i64().unwrap();
        xs.push(x);
        if x > mx {
            mx = x;
        }
        sum_xs += x;
        sum_bits += bit_length(x as u64);
    }

    if p == 0 {
        println!("{}", sum_bits + n);
        return;
    }
    if mx == 0 {
        println!("{}", p + n);
        return;
    }
    if mx == 1 {
        println!("{}", p + n + sum_xs);
        return;
    }

    let k_max = (bit_length(mx as u64) - 1).min(20) as usize;

    let single_block_min = |cache: &mut [i64]| -> i64 {
        let mut cost = |k: usize| -> i64 {
            if cache[k] != -1 {
                return cache[k];
            }
            let v = if k == 0 {
                sum_xs
            } else {
                let shift = k as u32;
                let mut s = (k as i64) * n;
                for &x in &xs {
                    s += x >> shift;
                }
                s
            };
            cache[k] = v;
            v
        };

        let mut lo = 0usize;
        let mut hi = k_max;
        while lo < hi {
            let mid = (lo + hi) >> 1;
            if cost(mid) <= cost(mid + 1) {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        cost(lo)
    };

    if p >= (k_max as i64) * n {
        let mut cache = vec![-1i64; k_max + 1];
        println!("{}", single_block_min(&mut cache) + p + n);
        return;
    }

    if p >= 64 {
        let k0 = (bit_length((sum_xs / n) as u64) - 1).max(0) as usize;
        let mut cache = vec![-1i64; k_max + 1];
        cache[0] = sum_xs;
        let c_k0 = if k0 == 0 {
            sum_xs
        } else {
            let shift = k0 as u32;
            let mut s = (k0 as i64) * n;
            for &x in &xs {
                s += x >> shift;
            }
            s
        };
        if k0 <= k_max {
            cache[k0] = c_k0;
        }
        if c_k0 - sum_bits <= p {
            println!("{}", single_block_min(&mut cache) + p + n);
            return;
        }
    }

    const INF: i64 = 1 << 60;
    let mut d_buf = [p; 21];
    let d = &mut d_buf[..=k_max];
    let mut m = p;

    for &x in &xs {
        let mut best = INF;
        for (k, dk) in d.iter_mut().enumerate() {
            let prev = (*dk).min(m);
            let cur = prev + (x >> k) + (k as i64);
            *dk = cur;
            if cur < best {
                best = cur;
            }
        }
        m = best + p;
    }

    println!("{}", (m - p) + n);
}
