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
    fn skip_ws(&mut self) {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline]
    fn next_char_idx(&mut self) -> usize {
        self.skip_ws();
        let c = (self.buf[self.pos] - b'A') as usize;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        c
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        self.skip_ws();
        let len = self.buf.len();
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }

    let mut sc = Scanner::new(&input);
    let ra = sc.next_i64() as usize;
    let rb = sc.next_i64() as usize;

    let mut runs_a: Vec<(usize, i64)> = Vec::with_capacity(ra);
    for _ in 0..ra {
        let c = sc.next_char_idx();
        let cnt = sc.next_i64();
        if let Some(last) = runs_a.last_mut() {
            if last.0 == c {
                last.1 += cnt;
                continue;
            }
        }
        runs_a.push((c, cnt));
    }

    let mut runs_b: Vec<(usize, i64)> = Vec::with_capacity(rb);
    for _ in 0..rb {
        let c = sc.next_char_idx();
        let cnt = sc.next_i64();
        if let Some(last) = runs_b.last_mut() {
            if last.0 == c {
                last.1 += cnt;
                continue;
            }
        }
        runs_b.push((c, cnt));
    }

    let n = runs_a.len();
    let m = runs_b.len();
    let stride = m + 1;

    let mut b_pos: [Vec<usize>; 26] = std::array::from_fn(|_| Vec::new());
    let mut b_cnt: [Vec<i64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut b_pref = vec![0i64; m + 1];
    let mut b_tot = [0i64; 26];
    let mut b_occ_idx = vec![0usize; m + 1];

    for j in 1..=m {
        let (c, cnt) = runs_b[j - 1];
        b_occ_idx[j] = b_pos[c].len();
        b_pos[c].push(j - 1);
        b_cnt[c].push(cnt);
        b_tot[c] += cnt;
        b_pref[j] = b_tot[c];
    }

    let mut dp = vec![0i64; (n + 1) * stride];
    let mut a_row_off: [Vec<usize>; 26] = std::array::from_fn(|_| Vec::new());
    let mut a_cnt: [Vec<i64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut a_tot = [0i64; 26];

    for i in 1..=n {
        let (c, cnt_a) = runs_a[i - 1];
        let prev_off = (i - 1) * stride;
        let cur_off = i * stride;

        a_row_off[c].push(prev_off);
        a_cnt[c].push(cnt_a);
        a_tot[c] += cnt_a;
        let tot_a = a_tot[c];

        let rows_c = &a_row_off[c];
        let cnts_a = &a_cnt[c];
        let pos_b_c = &b_pos[c];
        let cnts_b = &b_cnt[c];
        let ka_start = rows_c.len() - 1;

        let mut prev_val = 0i64;
        for j in 1..=m {
            let up = dp[prev_off + j];
            let mut best = if up > prev_val { up } else { prev_val };

            if runs_b[j - 1].0 == c {
                let mut ka = ka_start;
                let mut kb = b_occ_idx[j];
                let mut ca = cnt_a;
                let mut cb = cnts_b[kb];
                let cap = tot_a.min(b_pref[j]);

                loop {
                    let d_pq = dp[rows_c[ka] + pos_b_c[kb]];
                    if ca < cb {
                        let val = d_pq + ca;
                        if val > best {
                            best = val;
                        }
                        if d_pq + cap <= best || ka == 0 {
                            break;
                        }
                        ka -= 1;
                        ca += cnts_a[ka];
                    } else if cb < ca {
                        let val = d_pq + cb;
                        if val > best {
                            best = val;
                        }
                        if d_pq + cap <= best || kb == 0 {
                            break;
                        }
                        kb -= 1;
                        cb += cnts_b[kb];
                    } else {
                        let val = d_pq + ca;
                        if val > best {
                            best = val;
                        }
                        if d_pq + cap <= best || ka == 0 || kb == 0 {
                            break;
                        }
                        ka -= 1;
                        kb -= 1;
                        ca += cnts_a[ka];
                        cb += cnts_b[kb];
                    }
                }
            }

            dp[cur_off + j] = best;
            prev_val = best;
        }
    }

    println!("{}", dp[n * stride + m]);
}
