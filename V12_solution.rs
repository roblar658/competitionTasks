use std::cmp::{max, min};
use std::io::{self, Read};

#[inline(always)]
fn huffman_4(mut h: [u32; 4], length: u32) -> u32 {
    if h[0] > h[1] {
        h.swap(0, 1);
    }
    if h[2] > h[3] {
        h.swap(2, 3);
    }
    if h[0] > h[2] {
        h.swap(0, 2);
    }
    if h[1] > h[3] {
        h.swap(1, 3);
    }
    if h[1] > h[2] {
        h.swap(1, 2);
    }
    if h[0] + h[1] > h[3] {
        length << 1
    } else {
        3 * length - (h[3] << 1) - h[2]
    }
}

#[inline]
fn huffman_from_slice(a: &mut [u32], d: usize, length: u32) -> u32 {
    if d <= 2 {
        return length;
    }
    for i in 1..d {
        let key = a[i];
        let mut j = i;
        while j > 0 && a[j - 1] > key {
            a[j] = a[j - 1];
            j -= 1;
        }
        a[j] = key;
    }
    if d == 3 {
        return (length << 1) - a[2];
    }
    if d == 4 {
        return if a[0] + a[1] > a[3] {
            length << 1
        } else {
            3 * length - (a[3] << 1) - a[2]
        };
    }

    let mut b = [0u32; 26];
    let mut q1 = 0usize;
    let mut q2 = 0usize;
    let mut b_len = 0usize;
    let mut total = 0u32;

    for _ in 0..(d - 1) {
        let x = if q1 < d && (q2 == b_len || a[q1] <= b[q2]) {
            let v = a[q1];
            q1 += 1;
            v
        } else {
            let v = b[q2];
            q2 += 1;
            v
        };
        let y = if q1 < d && (q2 == b_len || a[q1] <= b[q2]) {
            let v = a[q1];
            q1 += 1;
            v
        } else {
            let v = b[q2];
            q2 += 1;
            v
        };
        let merged = x + y;
        total += merged;
        b[b_len] = merged;
        b_len += 1;
    }
    total
}

#[inline]
fn huffman_exact(cnt: &[u32; 26], used: &[u8; 26], d: usize, length: u32, max_f: u32) -> u32 {
    if d <= 2 {
        return length;
    }
    if d == 3 {
        return (length << 1) - max_f;
    }
    if d == 4 {
        return huffman_4(
            [
                cnt[used[0] as usize],
                cnt[used[1] as usize],
                cnt[used[2] as usize],
                cnt[used[3] as usize],
            ],
            length,
        );
    }
    let mut buf = [0u32; 26];
    for k in 0..d {
        buf[k] = cnt[used[k] as usize];
    }
    huffman_from_slice(&mut buf[..], d, length)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let n: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let _ = it.next();
    let h_cost: u64 = it.next().unwrap().parse().unwrap();
    let s_bytes = it.next().unwrap().as_bytes();

    if h_cost == 0 {
        println!("{}", n);
        return;
    }

    let mut cmap = [255u8; 26];
    let mut actual_a = 0usize;
    let mut rchar: Vec<u8> = Vec::with_capacity(n);
    let mut rlen: Vec<u32> = Vec::with_capacity(n);
    let mut total_cnt = [0u32; 26];

    let mut prev = 255u8;
    for &b in s_bytes {
        let raw = (b - b'A') as usize;
        let mut c = cmap[raw];
        if c == 255u8 {
            c = actual_a as u8;
            cmap[raw] = c;
            actual_a += 1;
        }
        total_cnt[c as usize] += 1;
        if c == prev {
            let last_idx = rlen.len() - 1;
            rlen[last_idx] += 1;
        } else {
            rchar.push(c);
            rlen.push(1);
            prev = c;
        }
    }

    let total_h = huffman_from_slice(&mut total_cnt[..], actual_a, n as u32) as u64;
    if total_h - (n as u64) <= h_cost {
        println!("{}", total_h + h_cost);
        return;
    }

    let m = rchar.len();
    let mut pref_len = vec![0u32; m + 1];
    for k in 0..m {
        pref_len[k + 1] = pref_len[k] + rlen[k];
    }

    let mut xlogx = vec![0.0f64; n + 1];
    for k in 1..(n + 1) {
        let kf = k as f64;
        xlogx[k] = kf * kf.log2();
    }

    let mut dp = vec![0u64; m + 1];
    let mut base_lb = vec![0u64; m + 1];
    dp[1] = h_cost + (rlen[0] as u64);
    base_lb[1] = dp[1];

    let mut pref_cnt = [0u32; 26];
    let mut pref_used = [0u8; 26];
    pref_cnt[rchar[0] as usize] = rlen[0];
    pref_used[0] = rchar[0];
    let mut pref_distinct = 1usize;
    let mut pref_max_f = rlen[0];

    for i in 2..(m + 1) {
        let c1 = rchar[i - 1] as usize;
        let l1 = rlen[i - 1];

        let p_old = pref_cnt[c1];
        let p_new = p_old + l1;
        pref_cnt[c1] = p_new;
        if p_old == 0 {
            pref_used[pref_distinct] = c1 as u8;
            pref_distinct += 1;
        }
        if p_new > pref_max_f {
            pref_max_f = p_new;
        }

        let plen = pref_len[i];
        let pref_h = huffman_exact(&pref_cnt, &pref_used, pref_distinct, plen, pref_max_f) as u64;
        if pref_h - (plen as u64) <= h_cost {
            dp[i] = pref_h + h_cost;
            base_lb[i] = h_cost + (plen as u64);
            continue;
        }

        let mut best_minus_h = min(dp[i - 1] + (l1 as u64), pref_h);
        if base_lb[i - 1] + (l1 as u64) >= best_minus_h {
            dp[i] = best_minus_h + h_cost;
            base_lb[i] = max(best_minus_h, h_cost + (plen as u64));
            continue;
        }

        let mut cnt = [0u32; 26];
        let mut used = [0u8; 26];
        cnt[c1] = l1;
        used[0] = c1 as u8;
        let mut distinct = 1usize;
        let mut max_f = l1;
        let mut length = l1;
        let mut sum_flogf = xlogx[l1 as usize];
        let mut lb = l1;

        let mut j = i - 1;
        while j > 1 {
            j -= 1;
            let c = rchar[j] as usize;
            let rl = rlen[j];
            let old = cnt[c];
            let new = old + rl;
            cnt[c] = new;
            if old == 0 {
                used[distinct] = c as u8;
                distinct += 1;
            }
            if new > max_f {
                max_f = new;
            }
            length += rl;
            sum_flogf += xlogx[new as usize] - xlogx[old as usize];
            lb += rl;

            let dp_j = dp[j];
            let blb_j = base_lb[j];

            if distinct <= 2 {
                if blb_j + (length as u64) >= best_minus_h {
                    break;
                }
                let cand = dp_j + (length as u64);
                if cand < best_minus_h {
                    best_minus_h = cand;
                }
                if blb_j + (length as u64) >= best_minus_h {
                    break;
                }
            } else if distinct == 3 {
                let h_val = (length << 1) - max_f;
                lb = h_val;
                if blb_j + (h_val as u64) >= best_minus_h {
                    break;
                }
                let cand = dp_j + (h_val as u64);
                if cand < best_minus_h {
                    best_minus_h = cand;
                }
                if blb_j + (h_val as u64) >= best_minus_h {
                    break;
                }
            } else {
                let two_l = length << 1;
                let lb2 = two_l - max_f;
                if lb2 > lb {
                    lb = lb2;
                }
                let ent_lb = (xlogx[length as usize] - sum_flogf + 0.999999) as u32;
                if ent_lb > lb {
                    lb = ent_lb;
                }

                if blb_j + (lb as u64) >= best_minus_h {
                    break;
                }

                if dp_j + (lb as u64) < best_minus_h {
                    let skew_term = (xlogx[(length - max_f) as usize] + xlogx[max_f as usize]
                        - sum_flogf
                        + 0.999999) as u32;
                    let lb_skew = min(length + skew_term, two_l);
                    if lb_skew > lb {
                        lb = lb_skew;
                        if blb_j + (lb as u64) >= best_minus_h {
                            break;
                        }
                        if dp_j + (lb as u64) >= best_minus_h {
                            continue;
                        }
                    }

                    let h_val = huffman_exact(&cnt, &used, distinct, length, max_f);
                    lb = h_val;
                    let cand = dp_j + (h_val as u64);
                    if cand < best_minus_h {
                        best_minus_h = cand;
                    }
                    if blb_j + (h_val as u64) >= best_minus_h {
                        break;
                    }
                }
            }
        }

        dp[i] = best_minus_h + h_cost;
        base_lb[i] = max(best_minus_h, h_cost + (plen as u64));
    }

    println!("{}", dp[m]);
}
