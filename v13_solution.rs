use std::io::{self, BufRead, BufWriter, Write};

struct FastScanner<R> {
    reader: R,
    buf: Vec<u8>,
    pos: usize,
}

impl<R: BufRead> FastScanner<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            buf: Vec::new(),
            pos: 0,
        }
    }

    #[inline(always)]
    fn next_byte(&mut self) -> Option<u8> {
        if self.pos >= self.buf.len() {
            self.buf.clear();
            let n = self.reader.read_until(b'\n', &mut self.buf).ok()?;
            if n == 0 {
                return None;
            }
            self.pos = 0;
        }
        let b = self.buf[self.pos];
        self.pos += 1;
        Some(b)
    }

    fn next_i64(&mut self) -> Option<i64> {
        let mut b = self.next_byte()?;
        while b.is_ascii_whitespace() {
            b = self.next_byte()?;
        }
        let mut neg = false;
        if b == b'-' {
            neg = true;
            b = self.next_byte()?;
        }
        let mut val: i64 = 0;
        while b.is_ascii_digit() {
            val = val * 10 + (b - b'0') as i64;
            match self.next_byte() {
                Some(next) => b = next,
                None => break,
            }
        }
        Some(if neg { -val } else { val })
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
    let stdin = io::stdin();
    let mut scanner = FastScanner::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let n = match scanner.next_i64() {
        Some(v) => v,
        None => return,
    };
    let p = match scanner.next_i64() {
        Some(v) => v,
        None => return,
    };

    if n == 0 {
        writeln!(out, "0").unwrap();
        return;
    }

    let n_usize = n as usize;
    let mut xs = Vec::with_capacity(n_usize);
    let mut mx: i64 = 0;
    let mut sum_xs: i64 = 0;
    let mut sum_bits: i64 = 0;

    for _ in 0..n_usize {
        let x = scanner.next_i64().unwrap_or(0);
        xs.push(x);
        if x > mx {
            mx = x;
        }
        sum_xs += x;
        sum_bits += bit_length(x as u64);
    }

    if p == 0 {
        writeln!(out, "{}", sum_bits + n).unwrap();
        return;
    }
    if mx == 0 {
        writeln!(out, "{}", p + n).unwrap();
        return;
    }
    if mx == 1 {
        writeln!(out, "{}", p + n + sum_xs).unwrap();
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

    // Hurtigspor når én blokk er garantert optimal
    if p >= (k_max as i64) * n {
        let mut cache = vec![-1i64; k_max + 1];
        writeln!(out, "{}", single_block_min(&mut cache) + p + n).unwrap();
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
            writeln!(out, "{}", single_block_min(&mut cache) + p + n).unwrap();
            return;
        }
    }

    // Direkte DP i 21-elements stack-array uten heap-allokering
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

    writeln!(out, "{}", (m - p) + n).unwrap();
}
