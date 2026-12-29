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
        if self.pos < n && b[self.pos] == b'0' && (self.pos + 1 == n || b[self.pos + 1] <= b' ') {
            self.pos += 1;
            return 0;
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

    let m = sc.next_i64() as usize;
    let k_max = sc.next_i64() as usize;
    let h_scan = sc.next_i64();

    let mut eobn_tbl = vec![0i64; m + 1];
    for (len, slot) in eobn_tbl.iter_mut().enumerate().skip(1) {
        *slot = 3 + (usize::BITS - len.leading_zeros()) as i64;
    }

    let mut gap_cost = [0i64; 63];
    for (g, slot) in gap_cost.iter_mut().enumerate() {
        *slot = (((g >> 4) as i64) * 11) + (((g & 15) >> 2) as i64);
    }

    let mut bl_cost = [0i64; 1024];
    for (v, slot) in bl_cost.iter_mut().enumerate().skip(1) {
        *slot = 3 + (((usize::BITS - v.leading_zeros()) as i64) << 1);
    }

    let mut pair_cnt = [[0i64; 64]; 64];
    let mut amp_pos = [0i64; 64];
    let mut nz_at_pos = [0i64; 64];

    // CSR storage for per-block nonzero positions
    let mut nz_data: Vec<u8> = Vec::with_capacity(m * 16);
    let mut block_end = vec![0usize; m];
    let mut block_ptr = vec![0usize; m];

    for b in 0..m {
        block_ptr[b] = nz_data.len();
        let mut prev = 0usize;
        for pos in 1..=63 {
            let v = sc.next_i64();
            if v != 0 {
                let a = v.unsigned_abs() as usize;
                amp_pos[pos] += bl_cost[a];
                nz_at_pos[pos] += 1;
                pair_cnt[prev][pos] += 1;
                prev = pos;
                nz_data.push(pos as u8);
            }
        }
        block_end[b] = nz_data.len();
    }

    // Part 1: O(63^2) prefix sums
    let mut amp_pref = [0i64; 64];
    for p in 1..=63 {
        amp_pref[p] = amp_pref[p - 1] + amp_pos[p];
    }

    let mut col_pref = [[0i64; 64]; 64];
    for pos in 1..=63 {
        let mut s = 0i64;
        for l in 1..=pos {
            s += pair_cnt[l - 1][pos];
            col_pref[l][pos] = s;
        }
    }

    let mut inter_col = [[0i64; 64]; 64];
    for b_pos in 2..=63 {
        let mut s = 0i64;
        for l in (1..b_pos).rev() {
            let c = pair_cnt[l][b_pos];
            if c != 0 {
                s += c * gap_cost[b_pos - l - 1];
            }
            inter_col[l][b_pos] = s;
        }
    }

    let mut cost = [[0i64; 64]; 64];
    for l in 1..=63 {
        let amp_l = amp_pref[l - 1];
        let mut act = 0i64;
        let mut lead = 0i64;
        let mut inter = 0i64;
        for r in l..=63 {
            let cp = col_pref[l][r];
            act += cp;
            if cp != 0 {
                lead += cp * gap_cost[r - l];
            }
            inter += inter_col[l][r];
            cost[l][r] =
                h_scan + (amp_pref[r] - amp_l) + lead + inter + ((act - nz_at_pos[r]) << 2);
        }
    }

    // Part 2: O(63 * M) Incremental Reverse-Sweep Interval-Merging
    let mut buckets: [Vec<usize>; 64] = std::array::from_fn(|_| Vec::new());
    let mut base_rl = vec![0usize; m + 2];
    let mut rl = vec![0usize; m + 2];
    let mut base_eobn = 0i64;

    for b in 0..m {
        if block_ptr[b] < block_end[b] {
            let first = nz_data[block_ptr[b]] as usize;
            buckets[first].push(b + 1);
        } else {
            let b1 = b + 1;
            let left = base_rl[b1 - 1];
            let right = base_rl[b1 + 1];
            let nl = left + right + 1;
            base_eobn += eobn_tbl[nl] - eobn_tbl[left] - eobn_tbl[right];
            base_rl[b1 - left] = nl;
            base_rl[b1 + right] = nl;
        }
    }

    let mut tmp_bkt = Vec::new();
    for l in 1..=63 {
        cost[l][63] += base_eobn;
        if l < 63 {
            rl.copy_from_slice(&base_rl);
            let mut eobn = base_eobn;
            for r in ((l + 1)..=63).rev() {
                for &b1 in &buckets[r] {
                    let left = rl[b1 - 1];
                    let right = rl[b1 + 1];
                    let nl = left + right + 1;
                    eobn += eobn_tbl[nl] - eobn_tbl[left] - eobn_tbl[right];
                    rl[b1 - left] = nl;
                    rl[b1 + right] = nl;
                }
                cost[l][r - 1] += eobn;
            }
        }

        std::mem::swap(&mut tmp_bkt, &mut buckets[l]);
        for &b1 in &tmp_bkt {
            let b = b1 - 1;
            block_ptr[b] += 1;
            if block_ptr[b] < block_end[b] {
                let nxt_pos = nz_data[block_ptr[b]] as usize;
                buckets[nxt_pos].push(b1);
            } else {
                let left = base_rl[b1 - 1];
                let right = base_rl[b1 + 1];
                let nl = left + right + 1;
                base_eobn += eobn_tbl[nl] - eobn_tbl[left] - eobn_tbl[right];
                base_rl[b1 - left] = nl;
                base_rl[b1 + right] = nl;
            }
        }
        tmp_bkt.clear();
    }

    let single_scan_bits = cost[1][63];
    let k_lim = k_max.min(63);

    const INF: i64 = 1i64 << 60;
    let mut dp = [[INF; 65]; 11];
    let mut nxt = [[0usize; 65]; 11];
    for l in 1..=63 {
        dp[1][l] = cost[l][63];
        nxt[1][l] = 63;
    }

    let mut best_bits = single_scan_bits;
    let mut best_k = 1usize;

    for s in 2..=k_lim {
        let max_r = 64 - s;
        let l_end = if s == k_lim { 1 } else { max_r };
        for l in 1..=l_end {
            let mut best = INF;
            let mut br = 0usize;
            for r in l..=max_r {
                let v = cost[l][r] + dp[s - 1][r + 1];
                if v < best {
                    best = v;
                    br = r;
                }
            }
            dp[s][l] = best;
            nxt[s][l] = br;
        }
        if dp[s][1] < best_bits {
            best_bits = dp[s][1];
            best_k = s;
        }
    }

    let mut out = String::with_capacity(128);
    let _ = writeln!(out, "{} {} {}", best_bits, best_k, single_scan_bits);
    let mut l = 1usize;
    for rem in (1..=best_k).rev() {
        let r = nxt[rem][l];
        if rem < best_k {
            out.push(' ');
        }
        let _ = write!(out, "{}", r);
        l = r + 1;
    }
    out.push('\n');
    print!("{}", out);
}
