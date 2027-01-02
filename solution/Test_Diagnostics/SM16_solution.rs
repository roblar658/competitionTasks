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
    fn next_usize(&mut self) -> usize {
        self.skip_ws();
        let mut v = 0usize;
        let len = self.buf.len();
        while self.pos < len {
            let b = self.buf[self.pos];
            if b <= b' ' {
                break;
            }
            v = v * 10 + (b - b'0') as usize;
            self.pos += 1;
        }
        v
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

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let m = sc.next_usize();
    let alpha = sc.next_f64();
    let mf = m as f64;
    let bonf_thr = alpha / mf;

    // Flat 2048-bucket counting sort over [0, 1] using IEEE-754 u64 bit keys
    const NB: usize = 2048;
    const SCALE: f64 = NB as f64;

    let mut raw_bits = Vec::with_capacity(m);
    let mut counts = [0u32; NB];
    let mut r_naive = 0usize;
    let mut r_bonf = 0usize;

    for _ in 0..m {
        let x = sc.next_f64() + 0.0;
        if x <= alpha {
            r_naive += 1;
            if x <= bonf_thr {
                r_bonf += 1;
            }
        }
        let b = ((x * SCALE) as usize).min(NB - 1);
        counts[b] += 1;
        raw_bits.push(x.to_bits());
    }

    let mut starts = [0usize; NB + 1];
    for b in 0..NB {
        starts[b + 1] = starts[b] + counts[b] as usize;
    }

    let mut cursors = starts;
    let mut sorted = vec![0u64; m];
    for &bits in &raw_bits {
        let x = f64::from_bits(bits);
        let b = ((x * SCALE) as usize).min(NB - 1);
        let idx = cursors[b];
        sorted[idx] = bits;
        cursors[b] = idx + 1;
    }

    for b in 0..NB {
        let s = starts[b];
        let e = starts[b + 1];
        if e - s > 1 {
            sorted[s..e].sort_unstable();
        }
    }

    // Holm-Bonferroni: scan forward from r_bonf to r_naive
    let mut r_holm = r_naive;
    for i in r_bonf..r_naive {
        let pv = f64::from_bits(sorted[i]);
        if pv > alpha / ((m - i) as f64) {
            r_holm = i;
            break;
        }
    }

    // Single backward pass for r_bh, min_q, med_q, max_rej_q
    let mid = (m + 1) >> 1;
    let mut r_bh = 0usize;
    let mut cur_min = 1.0f64;
    let mut med_q = 1.0f64;
    let mut max_rej_q = 0.0f64;

    for idx in (0..m).rev() {
        let rank = idx + 1;
        let pv = f64::from_bits(sorted[idx]);
        let qv = (mf / (rank as f64)) * pv;
        if qv < cur_min {
            cur_min = qv;
        }
        if r_bh == 0 && rank <= r_naive && pv <= ((rank as f64) / mf) * alpha {
            r_bh = rank;
            max_rej_q = cur_min;
        }
        if rank == mid {
            med_q = cur_min;
        }
    }
    let min_q = cur_min;
    let fwer = -((mf * (-alpha).ln_1p()).exp_m1());

    let out = format!(
        "{:.6}\n{} {} {} {}\n{:.6} {:.6} {:.6}\n",
        fwer, r_naive, r_bonf, r_holm, r_bh, min_q, med_q, max_rej_q
    );
    io::stdout().write_all(out.as_bytes()).unwrap();
}
