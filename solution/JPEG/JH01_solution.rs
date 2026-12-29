use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let n = b.len();
        while self.pos < n && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < n && b[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < n && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let k_blocks = sc.next_i64() as usize;
    let lam = sc.next_i64();
    let eob_bits = sc.next_i64();
    let zrl_bits = sc.next_i64();

    let mut q = [0i64; 64];
    for qi in q.iter_mut().skip(1) {
        *qi = sc.next_i64();
    }

    let mut h_tbl = [[0i64; 11]; 16];
    for row in &mut h_tbl {
        for cell in row.iter_mut().skip(1) {
            *cell = sc.next_i64();
        }
    }

    let mut bl = [0usize; 1024];
    for (v, slot) in bl.iter_mut().enumerate().skip(1) {
        *slot = (usize::BITS - v.leading_zeros()) as usize;
    }

    let mut g_bits = [[0i64; 11]; 63];
    let mut gs = [[0i64; 63]; 11];
    for gap in 0..63 {
        let z_cost = ((gap >> 4) as i64) * zrl_bits;
        let rem = gap & 15;
        for s in 1..=10 {
            let b = z_cost + h_tbl[rem][s] + (s as i64);
            g_bits[gap][s] = b;
            gs[s][gap] = ((lam * b) << 12) + b;
        }
    }

    let eob_key = ((lam * eob_bits) << 12) + eob_bits;

    let mut sum_j: i64 = 0;
    let mut sum_d: i64 = 0;
    let mut sum_r: i64 = 0;
    let mut naive_sum_j: i64 = 0;
    let mut first_v = [0i64; 63];

    let mut nz_pos = [0usize; 64];
    let mut nz_sgn = [0i64; 64];
    let mut nz_cnt = [0usize; 64];
    let mut nz_t = [[0i64; 2]; 64];
    let mut nz_s = [[0usize; 2]; 64];
    let mut nz_dd = [[0i64; 2]; 64];

    let mut ev_pos = [0usize; 128];
    let mut ev_s = [0usize; 128];
    let mut ev_bkey = [0i64; 128];
    let mut ev_u = [0usize; 128];
    let mut ev_t = [0i64; 128];

    for blk in 0..k_blocks {
        let mut zero_d: i64 = 0;
        let mut naive_d: i64 = 0;
        let mut naive_r: i64 = 0;
        let mut prev_n: usize = 0;
        let mut m: usize = 0;

        for i in 1..=63 {
            let ci = sc.next_i64();
            if ci == 0 {
                continue;
            }
            let (a, sgn) = if ci > 0 { (ci, 1i64) } else { (-ci, -1i64) };
            let a2 = a * a;
            zero_d += a2;
            let qi = q[i];

            let vn = (a + (qi >> 1)) / qi;
            if vn == 0 {
                naive_d += a2;
            } else {
                let dn = a - vn * qi;
                naive_d += dn * dn;
                naive_r += g_bits[i - prev_n - 1][bl[vn as usize]];
                prev_n = i;
            }

            let mut base = a / qi;
            if base > 1023 {
                base = 1023;
            }
            let mut ceil_v = (a + qi - 1) / qi;
            if ceil_v > 1023 {
                ceil_v = 1023;
            }
            let lo = if base > 1 { base - 1 } else { 1 };

            let mut t0 = lo;
            let s0 = bl[lo as usize];
            let d0 = a - lo * qi;
            let mut dd0 = d0 * d0 - a2;
            let mut c_len = 1usize;

            if ceil_v > lo {
                let t1 = lo + 1;
                let s1 = bl[t1 as usize];
                let d1 = a - t1 * qi;
                let dd1 = d1 * d1 - a2;
                if ceil_v == t1 {
                    if s1 == s0 {
                        if dd1 < dd0 {
                            t0 = t1;
                            dd0 = dd1;
                        }
                    } else {
                        nz_t[m][1] = t1;
                        nz_s[m][1] = s1;
                        nz_dd[m][1] = dd1 << 12;
                        c_len = 2;
                    }
                } else {
                    let t2 = ceil_v;
                    let s2 = bl[t2 as usize];
                    let d2 = a - t2 * qi;
                    let dd2 = d2 * d2 - a2;
                    if s1 == s0 {
                        if dd1 < dd0 {
                            t0 = t1;
                            dd0 = dd1;
                        }
                        if s2 == s0 {
                            if dd2 < dd0 {
                                t0 = t2;
                                dd0 = dd2;
                            }
                        } else {
                            nz_t[m][1] = t2;
                            nz_s[m][1] = s2;
                            nz_dd[m][1] = dd2 << 12;
                            c_len = 2;
                        }
                    } else {
                        let (bt1, bdd1) = if dd2 < dd1 { (t2, dd2) } else { (t1, dd1) };
                        nz_t[m][1] = bt1;
                        nz_s[m][1] = s1;
                        nz_dd[m][1] = bdd1 << 12;
                        c_len = 2;
                    }
                }
            }

            nz_pos[m] = i;
            nz_sgn[m] = sgn;
            nz_t[m][0] = t0;
            nz_s[m][0] = s0;
            nz_dd[m][0] = dd0 << 12;
            nz_cnt[m] = c_len;
            m += 1;
        }

        if prev_n < 63 {
            naive_r += eob_bits;
        }
        naive_sum_j += naive_d + lam * naive_r;

        if m == 0 {
            sum_j += lam * eob_bits;
            sum_r += eob_bits;
            continue;
        }

        let mut ev_len = 0usize;
        let best = if blk == 0 {
            let mut nxt_u = [0usize; 65];
            let mut nxt_t = [0i64; 65];
            for u in (1..=m).rev() {
                let pos_i = nz_pos[u - 1];
                let mut cur_best = if pos_i == 63 { 0 } else { eob_key };
                let mut bu = 0usize;
                let mut bt = 0i64;
                for k in 0..ev_len {
                    let gap = ev_pos[k] - pos_i - 1;
                    let val = ev_bkey[k] + gs[ev_s[k]][gap];
                    if val < cur_best {
                        cur_best = val;
                        bu = ev_u[k];
                        bt = ev_t[k];
                    }
                }
                nxt_u[u] = bu;
                nxt_t[u] = bt;
                for ci in 0..nz_cnt[u - 1] {
                    ev_pos[ev_len] = pos_i;
                    ev_s[ev_len] = nz_s[u - 1][ci];
                    ev_bkey[ev_len] = nz_dd[u - 1][ci] + cur_best;
                    ev_u[ev_len] = u;
                    ev_t[ev_len] = nz_t[u - 1][ci];
                    ev_len += 1;
                }
            }
            let mut cur_best = eob_key;
            let mut bu = 0usize;
            let mut bt = 0i64;
            for k in 0..ev_len {
                let val = ev_bkey[k] + gs[ev_s[k]][ev_pos[k] - 1];
                if val < cur_best {
                    cur_best = val;
                    bu = ev_u[k];
                    bt = ev_t[k];
                }
            }
            let mut cur = bu;
            let mut ct = bt;
            while cur != 0 {
                let p = nz_pos[cur - 1];
                first_v[p - 1] = nz_sgn[cur - 1] * ct;
                ct = nxt_t[cur];
                cur = nxt_u[cur];
            }
            cur_best
        } else {
            for u in (0..m).rev() {
                let pos_i = nz_pos[u];
                let mut cur_best = if pos_i == 63 { 0 } else { eob_key };
                for k in 0..ev_len {
                    let gap = ev_pos[k] - pos_i - 1;
                    let val = ev_bkey[k] + gs[ev_s[k]][gap];
                    if val < cur_best {
                        cur_best = val;
                    }
                }
                for ci in 0..nz_cnt[u] {
                    ev_pos[ev_len] = pos_i;
                    ev_s[ev_len] = nz_s[u][ci];
                    ev_bkey[ev_len] = nz_dd[u][ci] + cur_best;
                    ev_len += 1;
                }
            }
            let mut cur_best = eob_key;
            for k in 0..ev_len {
                let val = ev_bkey[k] + gs[ev_s[k]][ev_pos[k] - 1];
                if val < cur_best {
                    cur_best = val;
                }
            }
            cur_best
        };

        let best_r = best & 4095;
        let best_j = zero_d + (best >> 12);
        sum_j += best_j;
        sum_d += best_j - lam * best_r;
        sum_r += best_r;
    }

    let mut out = String::with_capacity(512);
    let _ = writeln!(out, "{} {} {} {}", sum_j, sum_d, sum_r, naive_sum_j);
    for (i, &v) in first_v.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", v);
    }
    out.push('\n');
    print!("{}", out);
}
