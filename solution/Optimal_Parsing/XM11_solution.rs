use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let k: usize = it.next().unwrap().parse().unwrap();
    if k >= n - 1 {
        io::stdout().lock().write_all(b"1\n").unwrap();
        return;
    }

    let mut r_val: Vec<usize> = Vec::with_capacity(n);
    let mut r_cnt: Vec<i32> = Vec::with_capacity(n);
    let mut val_map = [usize::MAX; 51];
    let mut tot_by_val: Vec<i32> = Vec::new();

    let first: usize = it.next().unwrap().parse().unwrap();
    let mut prev = first;
    let mut cnt = 1i32;

    let mut push_run = |v: usize, c: i32| {
        let uid = if val_map[v] == usize::MAX {
            let id = tot_by_val.len();
            val_map[v] = id;
            tot_by_val.push(0);
            id
        } else {
            val_map[v]
        };
        r_val.push(uid);
        r_cnt.push(c);
        tot_by_val[uid] += c;
    };

    for _ in 1..n {
        let v: usize = it.next().unwrap().parse().unwrap();
        if v == prev {
            cnt += 1;
        } else {
            push_run(prev, cnt);
            prev = v;
            cnt = 1;
        }
    }
    push_run(prev, cnt);

    let m = r_val.len();
    if k == 0 || m == 1 {
        let out = format!("{}\n", m);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }
    let need = (n - k) as i32;
    if tot_by_val.iter().copied().max().unwrap_or(0) >= need {
        io::stdout().lock().write_all(b"1\n").unwrap();
        return;
    }

    let u = tot_by_val.len();
    let mut ub = m;
    let mut best_all = vec![0i32; m + 1];
    let mut best_val = vec![0i32; (m + 1) * u];

    for idx in 0..m {
        let x = r_val[idx];
        let c = r_cnt[idx];
        let hi = (idx + 1).min(ub - 1);
        for r in (1..=hi).rev() {
            let off = r * u + x;
            let p1 = best_val[off];
            let p2 = best_all[r - 1];
            let cand = p1.max(p2) + c;
            if cand > p1 {
                best_val[off] = cand;
            }
            if cand > best_all[r] {
                best_all[r] = cand;
                if cand >= need {
                    ub = r;
                    if ub == 1 {
                        io::stdout().lock().write_all(b"1\n").unwrap();
                        return;
                    }
                }
            }
        }
    }

    let out = format!("{}\n", ub);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
