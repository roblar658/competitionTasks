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

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let n = sc.next_i64() as usize;
    let budget = sc.next_i64();
    let nn = n * n;
    let mut flat_x = Vec::with_capacity(nn);
    for _ in 0..nn {
        flat_x.push(sc.next_i64());
    }

    if budget == 0 {
        let mut sse = 0i128;
        for &v in &flat_x {
            let vi = v as i128;
            sse += vi * vi;
        }
        println!("0 0 {}", sse);
        return;
    }

    // Fused 2x2 forward 2D Mallat Haar S-transform
    let mut c = flat_x.clone();
    let mut tmp = vec![0i64; nn];
    let mut m = n;
    while m >= 2 {
        let half = m >> 1;
        for r in 0..half {
            let r0 = (r << 1) * n;
            let r1 = r0 + n;
            let dst_top = r * m;
            let dst_bot = (half + r) * m;
            for j in 0..half {
                let j2 = j << 1;
                let a = c[r0 + j2];
                let b = c[r0 + j2 + 1];
                let u = c[r1 + j2];
                let v = c[r1 + j2 + 1];
                let s0 = (a + b) >> 1;
                let d0 = a - b;
                let s1 = (u + v) >> 1;
                let d1 = u - v;
                tmp[dst_top + j] = (s0 + s1) >> 1;
                tmp[dst_top + half + j] = (d0 + d1) >> 1;
                tmp[dst_bot + j] = s0 - s1;
                tmp[dst_bot + half + j] = d0 - d1;
            }
        }
        for r in 0..m {
            c[r * n..r * n + m].copy_from_slice(&tmp[r * m..(r + 1) * m]);
        }
        m = half;
    }

    let mut abs_c = vec![0i64; nn];
    let mut m_max = 0i64;
    for i in 0..nn {
        let av = c[i].abs();
        abs_c[i] = av;
        if av > m_max {
            m_max = av;
        }
    }
    if m_max == 0 {
        println!("0 0 0");
        return;
    }

    let b_max = (63 - (m_max as u64).leading_zeros()) as usize;
    let mut cnt_msb = vec![0i64; b_max + 1];
    for &av in &abs_c {
        if av > 0 {
            let p = (63 - (av as u64).leading_zeros()) as usize;
            cnt_msb[p] += 1;
        }
    }

    // Analytical complete-plane skipping
    let mut rem = budget;
    let mut bits_used = 0i64;
    let mut sig_count = 0i64;
    let mut stop_p: isize = -1;
    for p in (0..=b_max).rev() {
        let need = (nn as i64) + cnt_msb[p];
        if rem >= need {
            rem -= need;
            bits_used += need;
            sig_count += cnt_msb[p];
        } else {
            stop_p = p as isize;
            break;
        }
    }

    if stop_p < 0 {
        println!("{} {} 0", bits_used, sig_count);
        return;
    }

    let sp = stop_p as u32;
    let high_thresh = 1i64 << (sp + 1);
    let tp = 1i64 << sp;
    let mask = !(high_thresh - 1);

    let mut c_hat = vec![0i64; nn];
    for i in 0..nn {
        let av = abs_c[i];
        if av >= high_thresh {
            let rv = av & mask;
            c_hat[i] = if c[i] > 0 { rv } else { -rv };
        }
    }

    // Single partial plane: significance pass
    for i in 0..nn {
        let av = abs_c[i];
        if av >= high_thresh {
            continue;
        }
        if rem == 0 {
            break;
        }
        rem -= 1;
        bits_used += 1;
        if av >= tp {
            if rem == 0 {
                break;
            }
            rem -= 1;
            bits_used += 1;
            sig_count += 1;
            c_hat[i] = if c[i] > 0 { tp } else { -tp };
        }
    }

    // Single partial plane: refinement pass
    if rem > 0 {
        for i in 0..nn {
            let av = abs_c[i];
            if av < high_thresh {
                continue;
            }
            if rem == 0 {
                break;
            }
            rem -= 1;
            bits_used += 1;
            if (av & tp) != 0 {
                if c[i] > 0 {
                    c_hat[i] += tp;
                } else {
                    c_hat[i] -= tp;
                }
            }
        }
    }

    // Fused 2x2 inverse 2D Mallat Haar S-transform
    m = 2;
    while m <= n {
        let half = m >> 1;
        for r in 0..half {
            let src_top = r * n;
            let src_bot = (half + r) * n;
            let dst0 = (r << 1) * m;
            let dst1 = dst0 + m;
            for j in 0..half {
                let ll = c_hat[src_top + j];
                let lh = c_hat[src_top + half + j];
                let hl = c_hat[src_bot + j];
                let hh = c_hat[src_bot + half + j];
                let s1 = ll - (hl >> 1);
                let s0 = s1 + hl;
                let d1 = lh - (hh >> 1);
                let d0 = d1 + hh;
                let b = s0 - (d0 >> 1);
                let a = b + d0;
                let v = s1 - (d1 >> 1);
                let u = v + d1;
                let j2 = j << 1;
                tmp[dst0 + j2] = a;
                tmp[dst0 + j2 + 1] = b;
                tmp[dst1 + j2] = u;
                tmp[dst1 + j2 + 1] = v;
            }
        }
        for r in 0..m {
            c_hat[r * n..r * n + m].copy_from_slice(&tmp[r * m..(r + 1) * m]);
        }
        m <<= 1;
    }

    let mut sse = 0i128;
    for i in 0..nn {
        let diff = (flat_x[i] - c_hat[i]) as i128;
        sse += diff * diff;
    }
    println!("{} {} {}", bits_used, sig_count, sse);
}
