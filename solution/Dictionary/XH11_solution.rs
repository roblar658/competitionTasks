use std::collections::{BTreeSet, HashMap};
use std::io::{self, Read, Write};

#[inline]
fn update_cnt(
    key: u32,
    delta: i32,
    cnt: &mut HashMap<u32, i32>,
    buckets: &mut [BTreeSet<u32>],
    cur_max: &mut usize,
) {
    let entry = cnt.entry(key).or_insert(0);
    let old_c = *entry;
    let new_c = old_c + delta;
    *entry = new_c;
    if old_c >= 2 {
        buckets[old_c as usize].remove(&key);
    }
    if new_c >= 2 {
        let nc = new_c as usize;
        buckets[nc].insert(key);
        if nc > *cur_max {
            *cur_max = nc;
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut start = 0usize;
    while start < input.len() && input[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut end = input.len();
    while end > start && input[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let s = &input[start..end];
    let n = s.len();
    if n == 0 {
        return;
    }
    if n == 1 {
        println!("0 1\n{}", s[0] - b'A');
        return;
    }

    // Intrusive DLL + endpoint run-length tracking + O(1) Bucketed Priority Queue
    let mut sym: Vec<i32> = s.iter().map(|&c| (c - b'A') as i32).collect();
    let mut prev: Vec<i32> = (0..n).map(|i| i as i32 - 1).collect();
    let mut nxt: Vec<i32> = (0..n).map(|i| i as i32 + 1).collect();
    nxt[n - 1] = -1;

    let mut rlen = vec![1usize; n];
    let mut run_other: Vec<usize> = (0..n).collect();

    let mut cnt: HashMap<u32, i32> = HashMap::with_capacity(n);
    let mut occ: HashMap<u32, Vec<usize>> = HashMap::with_capacity(n);

    let mut i = 0usize;
    while i < n {
        let c = sym[i] as u32;
        let mut j = i + 1;
        while j < n && sym[j] == c as i32 {
            j += 1;
        }
        let len = j - i;
        rlen[i] = len;
        rlen[j - 1] = len;
        run_other[i] = j - 1;
        run_other[j - 1] = i;
        if len >= 2 {
            let key = (c << 16) | c;
            *cnt.entry(key).or_insert(0) += (len >> 1) as i32;
            occ.entry(key).or_default().push(i);
        }
        if j < n {
            let key = (c << 16) | (sym[j] as u32);
            *cnt.entry(key).or_insert(0) += 1;
            occ.entry(key).or_default().push(j - 1);
        }
        i = j;
    }

    let max_f = (n >> 1) + 1;
    let mut buckets: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); max_f + 1];
    let mut cur_max: usize = 0;
    for (&k, &c) in &cnt {
        if c >= 2 {
            let cu = c as usize;
            buckets[cu].insert(k);
            if cu > cur_max {
                cur_max = cu;
            }
        }
    }

    let mut num_rules: u32 = 0;
    let mut seq_len: usize = n;

    while cur_max >= 2 {
        while cur_max >= 2 && buckets[cur_max].is_empty() {
            cur_max -= 1;
        }
        if cur_max < 2 {
            break;
        }

        let best_key = *buckets[cur_max].iter().next().unwrap();
        buckets[cur_max].remove(&best_key);
        let ba = best_key >> 16;
        let bb = best_key & 0xFFFF;
        let r_sym = 26 + num_rules;
        num_rules += 1;
        cnt.insert(best_key, 0);

        let mut raw_occ = occ.remove(&best_key).unwrap_or_default();
        raw_occ.sort_unstable();

        if ba != bb {
            let mut last_u: Option<usize> = None;
            for u in raw_occ {
                if last_u == Some(u) {
                    continue;
                }
                last_u = Some(u);
                if sym[u] != ba as i32 {
                    continue;
                }
                let v_i = nxt[u];
                if v_i == -1 {
                    continue;
                }
                let v = v_i as usize;
                if sym[v] != bb as i32 {
                    continue;
                }

                let p_i = prev[u];
                if p_i != -1 {
                    let p = p_i as usize;
                    let sp = sym[p] as u32;
                    if sp == ba {
                        let old_l = rlen[u];
                        let start_r = run_other[u];
                        let new_l = old_l - 1;
                        rlen[start_r] = new_l;
                        rlen[p] = new_l;
                        run_other[start_r] = p;
                        run_other[p] = start_r;
                        if (old_l & 1) == 0 {
                            update_cnt((ba << 16) | ba, -1, &mut cnt, &mut buckets, &mut cur_max);
                        }
                    } else {
                        update_cnt((sp << 16) | ba, -1, &mut cnt, &mut buckets, &mut cur_max);
                    }
                }

                let q_i = nxt[v];
                if q_i != -1 {
                    let q = q_i as usize;
                    let sq = sym[q] as u32;
                    if sq == bb {
                        let old_l = rlen[v];
                        let end_r = run_other[v];
                        let new_l = old_l - 1;
                        rlen[q] = new_l;
                        rlen[end_r] = new_l;
                        run_other[q] = end_r;
                        run_other[end_r] = q;
                        let k_bb = (bb << 16) | bb;
                        if (old_l & 1) == 0 {
                            update_cnt(k_bb, -1, &mut cnt, &mut buckets, &mut cur_max);
                        }
                        if new_l >= 2 {
                            occ.entry(k_bb).or_default().push(q);
                        }
                    } else {
                        update_cnt((bb << 16) | sq, -1, &mut cnt, &mut buckets, &mut cur_max);
                    }
                }

                nxt[u] = q_i;
                if q_i != -1 {
                    prev[q_i as usize] = u as i32;
                }
                sym[v] = -1;
                sym[u] = r_sym as i32;
                seq_len -= 1;

                if p_i != -1 {
                    let p = p_i as usize;
                    let sp = sym[p] as u32;
                    if sp == r_sym {
                        let old_l = rlen[p];
                        let start_r = run_other[p];
                        let new_l = old_l + 1;
                        rlen[start_r] = new_l;
                        rlen[u] = new_l;
                        run_other[start_r] = u;
                        run_other[u] = start_r;
                        let k_rr = (r_sym << 16) | r_sym;
                        if (new_l & 1) == 0 {
                            update_cnt(k_rr, 1, &mut cnt, &mut buckets, &mut cur_max);
                        }
                        if old_l == 1 {
                            occ.entry(k_rr).or_default().push(start_r);
                        }
                    } else {
                        rlen[u] = 1;
                        run_other[u] = u;
                        let k_pr = (sp << 16) | r_sym;
                        update_cnt(k_pr, 1, &mut cnt, &mut buckets, &mut cur_max);
                        occ.entry(k_pr).or_default().push(p);
                    }
                } else {
                    rlen[u] = 1;
                    run_other[u] = u;
                }

                if q_i != -1 {
                    let q = q_i as usize;
                    let k_rq = (r_sym << 16) | (sym[q] as u32);
                    update_cnt(k_rq, 1, &mut cnt, &mut buckets, &mut cur_max);
                    occ.entry(k_rq).or_default().push(u);
                }
            }
        } else {
            let mut last_u: Option<usize> = None;
            for u in raw_occ {
                if last_u == Some(u) {
                    continue;
                }
                last_u = Some(u);
                if sym[u] != ba as i32 {
                    continue;
                }
                let p_i = prev[u];
                if p_i != -1 && sym[p_i as usize] == ba as i32 {
                    continue;
                }
                let v0_i = nxt[u];
                if v0_i == -1 || sym[v0_i as usize] != ba as i32 {
                    continue;
                }

                let len = rlen[u];
                let pairs = len >> 1;
                let rem = len & 1;

                if p_i != -1 {
                    let sp = sym[p_i as usize] as u32;
                    update_cnt((sp << 16) | ba, -1, &mut cnt, &mut buckets, &mut cur_max);
                }

                let mut cur = u as i32;
                let mut last_r = u;
                for _ in 0..pairs {
                    let cu = cur as usize;
                    let y = nxt[cu] as usize;
                    let after_y = nxt[y];
                    sym[cu] = r_sym as i32;
                    sym[y] = -1;
                    nxt[cu] = after_y;
                    if after_y != -1 {
                        prev[after_y as usize] = cu as i32;
                    }
                    last_r = cu;
                    cur = after_y;
                }
                seq_len -= pairs;

                let after_i = nxt[last_r];
                if rem == 0 {
                    if after_i != -1 {
                        let sa = sym[after_i as usize] as u32;
                        update_cnt((ba << 16) | sa, -1, &mut cnt, &mut buckets, &mut cur_max);
                    }
                } else {
                    let after = after_i as usize;
                    rlen[after] = 1;
                    run_other[after] = after;
                }

                rlen[u] = pairs;
                rlen[last_r] = pairs;
                run_other[u] = last_r;
                run_other[last_r] = u;
                if pairs >= 2 {
                    let k_rr = (r_sym << 16) | r_sym;
                    update_cnt(k_rr, (pairs >> 1) as i32, &mut cnt, &mut buckets, &mut cur_max);
                    occ.entry(k_rr).or_default().push(u);
                }

                if p_i != -1 {
                    let p = p_i as usize;
                    let k_pr = ((sym[p] as u32) << 16) | r_sym;
                    update_cnt(k_pr, 1, &mut cnt, &mut buckets, &mut cur_max);
                    occ.entry(k_pr).or_default().push(p);
                }
                if after_i != -1 {
                    let after = after_i as usize;
                    let k_rq = (r_sym << 16) | (sym[after] as u32);
                    update_cnt(k_rq, 1, &mut cnt, &mut buckets, &mut cur_max);
                    occ.entry(k_rq).or_default().push(last_r);
                }
            }
        }
    }

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(out, "{} {}", num_rules, seq_len).unwrap();
    let mut cur: i32 = 0;
    let mut first = true;
    while cur != -1 {
        if !first {
            out.write_all(b" ").unwrap();
        }
        first = false;
        let cu = cur as usize;
        write!(out, "{}", sym[cu]).unwrap();
        cur = nxt[cu];
    }
    out.write_all(b"\n").unwrap();
}
