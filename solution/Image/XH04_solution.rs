use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let rows: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let cols: usize = it.next().unwrap().parse().unwrap();
    let lam: i64 = it.next().unwrap().parse().unwrap();

    let mut grid = vec![0i64; rows * cols];
    for v in grid.iter_mut() {
        *v = it.next().unwrap().parse().unwrap();
    }
    let mut col_data = vec![vec![0i64; rows]; cols];
    for r in 0..rows {
        for c in 0..cols {
            col_data[c][r] = grid[r * cols + c];
        }
    }

    let sc1 = cols;
    let sr2 = cols * cols;
    let sr1 = rows * sr2;
    let mut dp = vec![0i64; rows * sr1];
    let mut err_mat = vec![0i64; cols * cols];
    let mut vals = Vec::with_capacity(rows * cols);

    for h in 1..=rows {
        for r1 in 0..=(rows - h) {
            let r2 = r1 + h - 1;
            let base_r1r2 = r1 * sr1 + r2 * sr2;

            for c1 in 0..cols {
                vals.clear();
                for c2 in c1..cols {
                    vals.extend_from_slice(&col_data[c2][r1..=r2]);
                    vals.sort_unstable();
                    let m = vals.len();
                    let half = m >> 1;
                    let lo_sum: i64 = vals[..half].iter().sum();
                    let hi_sum: i64 = vals[m - half..].iter().sum();
                    err_mat[c1 * cols + c2] = hi_sum - lo_sum;
                }
            }

            for w in 1..=cols {
                for c1 in 0..=(cols - w) {
                    let c2 = c1 + w - 1;
                    let e = err_mat[c1 * cols + c2];
                    let mut best = ((e + lam) << 9) | 1;
                    if e > lam {
                        let cc = c1 * sc1 + c2;
                        if h > 1 {
                            let b1 = r1 * sr1 + cc;
                            let b2 = r2 * sr2 + cc;
                            for rm in r1..r2 {
                                let cand = dp[b1 + rm * sr2] + dp[(rm + 1) * sr1 + b2];
                                if cand < best {
                                    best = cand;
                                }
                            }
                        }
                        if w > 1 {
                            let b3 = base_r1r2 + c1 * sc1;
                            let b4 = base_r1r2 + c2;
                            for cm in c1..c2 {
                                let cand = dp[b3 + cm] + dp[b4 + (cm + 1) * sc1];
                                if cand < best {
                                    best = cand;
                                }
                            }
                        }
                    }
                    dp[base_r1r2 + c1 * sc1 + c2] = best;
                }
            }
        }
    }

    let ans = dp[(rows - 1) * sr2 + (cols - 1)];
    println!("{} {}", ans >> 9, ans & 511);
}
