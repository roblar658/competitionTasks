use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0usize;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&input);

    let b_cnt = sc.next_usize();
    let t_cnt = sc.next_usize();

    // Deduplicate identical table tuples while keeping smallest original index
    let mut tables: Vec<(usize, i64, i64, i64, usize, usize)> = Vec::with_capacity(t_cnt);
    for t in 0..t_cnt {
        let mv = sc.next_usize();
        let lb = sc.next_usize();
        let bc = sc.next_usize() as i64;
        let uc = sc.next_usize() as i64;
        let lb_i64 = lb as i64;
        let mut dup = false;
        for &(emv, elb, ebc, euc, _, _) in &tables {
            if emv == mv && elb == lb_i64 && ebc == bc && euc == uc {
                dup = true;
                break;
            }
        }
        if !dup {
            let cap = if lb == 0 { mv } else { mv + (1usize << lb) - 1 };
            tables.push((mv, lb_i64, bc, uc, cap, t));
        }
    }

    let mut m_arr = vec![0i64; b_cnt];
    let mut bmax = vec![0usize; b_cnt];
    let mut s_clip = vec![[0i64; 16]; b_cnt];
    let mut c_esc = vec![[0i64; 16]; b_cnt];
    let mut total_sign = 0i64;

    for b in 0..b_cnt {
        let m = sc.next_usize();
        m_arr[b] = m as i64;
        let mut cnt = [0i64; 16];
        let mut mx = 0usize;
        for _ in 0..(m << 1) {
            let v = sc.next_usize();
            if v > mx {
                mx = v;
            }
            if v <= 15 {
                cnt[v] += 1;
            }
        }
        bmax[b] = mx;
        let mut esc = ((m << 1) as i64) - cnt[0];
        total_sign += esc;
        let mut s_acc = 0i64;
        for mv in 1..=15 {
            s_acc += esc;
            esc -= cnt[mv];
            s_clip[b][mv] = s_acc;
            c_esc[b][mv] = esc;
        }
    }

    let mut pref_max = vec![0usize; b_cnt + 1];
    let mut mx = 0usize;
    for b in 0..b_cnt {
        if bmax[b] > mx {
            mx = bmax[b];
        }
        pref_max[b + 1] = mx;
    }

    let mut suf_max = vec![0usize; b_cnt + 1];
    mx = 0;
    for b in (0..b_cnt).rev() {
        if bmax[b] > mx {
            mx = bmax[b];
        }
        suf_max[b] = mx;
    }

    const INF: i64 = 1i64 << 55;
    let mut best0_c = vec![INF; b_cnt];
    let mut best0_t = vec![0usize; b_cnt];
    let mut best2_c = vec![INF; b_cnt];
    let mut best2_t = vec![0usize; b_cnt];

    let mut table_p: Vec<(Vec<i64>, usize, usize)> = Vec::with_capacity(tables.len());
    for &(mv, lb, bc, uc, cap, t) in &tables {
        let mut p = vec![0i64; b_cnt + 1];
        let mut acc = 0i64;
        for b in 0..b_cnt {
            acc += bc * m_arr[b] + uc * s_clip[b][mv] + lb * c_esc[b][mv];
            p[b + 1] = acc;
        }
        for r0 in 1..(b_cnt - 1) {
            if pref_max[r0] > cap {
                break;
            }
            let c = p[r0];
            if c < best0_c[r0] {
                best0_c[r0] = c;
                best0_t[r0] = t;
            }
        }
        let p_end = p[b_cnt];
        for r1 in (2..b_cnt).rev() {
            if suf_max[r1] > cap {
                break;
            }
            let c = p_end - p[r1];
            if c < best2_c[r1] {
                best2_c[r1] = c;
                best2_t[r1] = t;
            }
        }
        table_p.push((p, cap, t));
    }

    let mut best_key = u64::MAX;
    for (p, cap, t1) in &table_p {
        let cap = *cap;
        let t1 = *t1 as u64;
        let mut min_lc = INF;
        let mut min_r0 = 0usize;
        for b in 1..(b_cnt - 1) {
            if bmax[b] > cap {
                min_lc = INF;
                continue;
            }
            let c0 = best0_c[b];
            if c0 < INF {
                let val = c0 - p[b];
                if val < min_lc {
                    min_lc = val;
                    min_r0 = b;
                }
            }
            let r1 = b + 1;
            let c2 = best2_c[r1];
            if min_lc < INF && c2 < INF {
                let cost = (min_lc + p[r1] + c2) as u64;
                let key = (cost << 25)
                    | ((min_r0 as u64) << 20)
                    | ((r1 as u64) << 15)
                    | ((best0_t[min_r0] as u64) << 10)
                    | (t1 << 5)
                    | (best2_t[r1] as u64);
                if key < best_key {
                    best_key = key;
                }
            }
        }
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    if best_key == u64::MAX {
        writeln!(out, "-1").unwrap();
    } else {
        let t2 = best_key & 31;
        let t1 = (best_key >> 5) & 31;
        let t0 = (best_key >> 10) & 31;
        let r1 = (best_key >> 15) & 31;
        let r0 = (best_key >> 20) & 31;
        let min_bits = (best_key >> 25) as i64 + total_sign;
        writeln!(out, "{} {} {} {} {} {}", min_bits, r0, r1, t0, t1, t2).unwrap();
    }
}
