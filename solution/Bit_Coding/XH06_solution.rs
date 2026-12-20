use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::io::{self, Read};

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let mut c0: usize = it.next().unwrap().parse().unwrap();
    let mut c1: usize = it.next().unwrap().parse().unwrap();
    let mut w: Vec<i64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();

    let g = gcd(c0, c1);
    c0 /= g;
    c1 /= g;

    if c0 == c1 {
        let mut pq: BinaryHeap<Reverse<i64>> = w.into_iter().map(Reverse).collect();
        let mut ans = 0i64;
        while pq.len() > 1 {
            let x = pq.pop().unwrap().0 + pq.pop().unwrap().0;
            ans += x;
            pq.push(Reverse(x));
        }
        println!("{}", ans * (g as i64));
        return;
    }

    w.sort_unstable_by(|a, b| b.cmp(a));
    if w[0] == w[n - 1] {
        let mut pq: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
        pq.push(Reverse(0));
        for _ in 0..(n - 1) {
            let d = pq.pop().unwrap().0;
            pq.push(Reverse(d + c0));
            pq.push(Reverse(d + c1));
        }
        let sum_d: i64 = pq.into_iter().map(|Reverse(d)| d as i64).sum();
        println!("{}", sum_d * w[0] * (g as i64));
        return;
    }

    let mut s_suf = vec![0i64; n + 1];
    for i in (0..n).rev() {
        s_suf[i] = s_suf[i + 1] + w[i];
    }

    let mut h_ent = vec![0.0f64; n + 1];
    for r in 0..n {
        let sr = s_suf[r] as f64;
        let mut acc = 0.0f64;
        for i in r..n {
            let wi = w[i] as f64;
            acc += wi * (sr / wi).ln();
        }
        h_ent[r] = acc;
    }

    let mut rho = 0.8f64;
    for _ in 0..25 {
        let fval = rho.powi(c0 as i32) + rho.powi(c1 as i32) - 1.0;
        let dfval = (c0 as f64) * rho.powi((c0 - 1) as i32)
            + (c1 as f64) * rho.powi((c1 - 1) as i32);
        rho -= fval / dfval;
    }

    let inv_r1 = 1.0 / rho;
    let inv_rc0 = rho.powi(-(c0 as i32));
    let inv_neg_ln_r = -1.0 / rho.ln();

    let r1 = rho;
    let r2 = r1 * r1;
    let r3 = r2 * r1;
    let mut p_lo = [0.0f64; 1024];
    let mut p_hi = [0.0f64; 1024];
    for a1 in 0..32 {
        for a0 in 0..32 {
            p_lo[(a1 << 5) | a0] = (a0 as f64) + (a1 as f64) * r1;
            p_hi[(a1 << 5) | a0] = (a0 as f64) * r2 + (a1 as f64) * r3;
        }
    }

    let lb_fn = |k: usize, state: u32, a0: usize| -> f64 {
        let mut rem_p = p_lo[(state & 1023) as usize] + p_hi[(state >> 10) as usize];
        let mut r = k;
        let mut base = 0i64;
        if state == a0 as u32 {
            let lim = k + if k + a0 < n { a0 - 1 } else { a0 };
            while r < lim && (w[r] as f64) * rem_p > (s_suf[r] as f64) {
                r += 1;
                rem_p -= 1.0;
            }
            if r == lim && r < n {
                base = (c0 as i64) * s_suf[r];
                rem_p *= inv_rc0;
                while r < n && (w[r] as f64) * rem_p > (s_suf[r] as f64) {
                    r += 1;
                    rem_p -= 1.0;
                }
            }
        } else {
            let lim = k + a0;
            while r < lim && (w[r] as f64) * rem_p > (s_suf[r] as f64) {
                r += 1;
                rem_p -= 1.0;
            }
            if r == lim && r < n {
                base = s_suf[r];
                rem_p *= inv_r1;
                while r < n && (w[r] as f64) * rem_p > (s_suf[r] as f64) {
                    r += 1;
                    rem_p -= 1.0;
                }
            }
        }
        if r == n {
            return base as f64;
        }
        let val = (h_ent[r] - (s_suf[r] as f64) * rem_p.ln()) * inv_neg_ln_r;
        if val > 0.0 {
            (base as f64) + val
        } else {
            base as f64
        }
    };

    let shift0 = 5 * (c0 - 1);
    let shift1 = 5 * (c1 - 1);
    let root: u32 = (1u32 << 25) | (1u32 << 5);

    // Beam-8 warm start for tight upper bound ub
    const BEAM: usize = 8;
    let mut ub = i64::MAX / 4;
    let mut layers: Vec<HashMap<u32, i64>> = (0..(2 * n)).map(|_| HashMap::new()).collect();
    layers[1].insert(root, 0);

    for s in 1..(2 * n) {
        let layer = std::mem::take(&mut layers[s]);
        if layer.is_empty() {
            continue;
        }
        let items: Vec<(u32, i64)> = if layer.len() > BEAM {
            let mut cand: Vec<(f64, i64, u32)> = layer
                .into_iter()
                .map(|(packed, cost)| {
                    let k = (packed & 31) as usize;
                    let st = (packed >> 5) & 0xF_FFFF;
                    ((cost as f64) + lb_fn(k, st, (st & 31) as usize), cost, packed)
                })
                .collect();
            cand.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            cand.into_iter().take(BEAM).map(|(_, c, p)| (p, c)).collect()
        } else {
            layer.into_iter().collect()
        };

        for (packed, cost) in items {
            if cost >= ub {
                continue;
            }
            let k = (packed & 31) as usize;
            let state = (packed >> 5) & 0xF_FFFF;
            let t_nodes = (packed >> 25) as usize;
            let a0 = (state & 31) as usize;
            let max_m = n - t_nodes;

            let mut nstate = state - 1;
            if nstate != 0 {
                let nk = k + 1;
                let mut ncost = cost;
                if (nstate & 31) == 0 {
                    let sk1 = s_suf[nk];
                    while (nstate & 31) == 0 {
                        nstate >>= 5;
                        ncost += sk1;
                    }
                }
                if ncost < ub {
                    let npacked = ((t_nodes as u32) << 25) | (nstate << 5) | (nk as u32);
                    let entry = layers[s + 1].entry(npacked).or_insert(i64::MAX);
                    if ncost < *entry {
                        *entry = ncost;
                    }
                }
            }

            if a0 <= max_m {
                let mut nstate = (state >> 5) + ((a0 as u32) << shift0) + ((a0 as u32) << shift1);
                let mut ncost = cost + s_suf[k];
                if a0 == max_m {
                    let mut rem_k = k;
                    let mut st = nstate;
                    while st != 0 {
                        rem_k += (st & 31) as usize;
                        st >>= 5;
                        if st != 0 {
                            ncost += s_suf[rem_k];
                        }
                    }
                    if ncost < ub {
                        ub = ncost;
                    }
                } else {
                    if (nstate & 31) == 0 {
                        let sk = s_suf[k];
                        while (nstate & 31) == 0 {
                            nstate >>= 5;
                            ncost += sk;
                        }
                    }
                    if ncost < ub {
                        let nt = t_nodes + a0;
                        let npacked = ((nt as u32) << 25) | (nstate << 5) | (k as u32);
                        let entry = layers[s + a0].entry(npacked).or_insert(i64::MAX);
                        if ncost < *entry {
                            *entry = ncost;
                        }
                    }
                }
            }
        }
    }

    // Exact pruned Breadth-First Layer DAG DP
    let mut ub_thresh = (ub as f64) - 0.999;
    let mut dp_layers: Vec<HashMap<u32, i64>> = (0..(2 * n)).map(|_| HashMap::new()).collect();
    if lb_fn(0, 1, 1) < ub_thresh {
        dp_layers[1].insert(root, 0);
    }

    for s in 1..(2 * n) {
        let layer = std::mem::take(&mut dp_layers[s]);
        if layer.is_empty() {
            continue;
        }
        for (packed, cost) in layer {
            if cost >= ub {
                continue;
            }
            let k = (packed & 31) as usize;
            let state = (packed >> 5) & 0xF_FFFF;
            let t_nodes = (packed >> 25) as usize;
            let a0 = (state & 31) as usize;
            let max_m = n - t_nodes;

            let mut nstate = state - 1;
            if nstate != 0 {
                let nk = k + 1;
                let mut ncost = cost;
                if (nstate & 31) == 0 {
                    let sk1 = s_suf[nk];
                    while (nstate & 31) == 0 {
                        nstate >>= 5;
                        ncost += sk1;
                    }
                }
                if (ncost as f64) + lb_fn(nk, nstate, (nstate & 31) as usize) < ub_thresh {
                    let npacked = ((t_nodes as u32) << 25) | (nstate << 5) | (nk as u32);
                    let entry = dp_layers[s + 1].entry(npacked).or_insert(i64::MAX);
                    if ncost < *entry {
                        *entry = ncost;
                    }
                }
            }

            if a0 <= max_m {
                let mut nstate = (state >> 5) + ((a0 as u32) << shift0) + ((a0 as u32) << shift1);
                let mut ncost = cost + s_suf[k];
                if a0 == max_m {
                    let mut rem_k = k;
                    let mut st = nstate;
                    while st != 0 {
                        rem_k += (st & 31) as usize;
                        st >>= 5;
                        if st != 0 {
                            ncost += s_suf[rem_k];
                        }
                    }
                    if ncost < ub {
                        ub = ncost;
                        ub_thresh = (ub as f64) - 0.999;
                    }
                } else {
                    if (nstate & 31) == 0 {
                        let sk = s_suf[k];
                        while (nstate & 31) == 0 {
                            nstate >>= 5;
                            ncost += sk;
                        }
                    }
                    if (ncost as f64) + lb_fn(k, nstate, (nstate & 31) as usize) < ub_thresh {
                        let nt = t_nodes + a0;
                        let npacked = ((nt as u32) << 25) | (nstate << 5) | (k as u32);
                        let entry = dp_layers[s + a0].entry(npacked).or_insert(i64::MAX);
                        if ncost < *entry {
                            *entry = ncost;
                        }
                    }
                }
            }
        }
    }

    println!("{}", ub * (g as i64));
}
