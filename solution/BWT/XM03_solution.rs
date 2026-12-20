use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim().as_bytes();
    let n = s.len();

    // O(N) Duval Lyndon factorization
    let mut factors: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < n {
        let mut j = i + 1;
        let mut k = i;
        while j < n && s[k] <= s[j] {
            if s[k] < s[j] {
                k = i;
            } else {
                k += 1;
            }
            j += 1;
        }
        let p = j - k;
        while i <= k {
            factors.push((i, i + p));
            i += p;
        }
    }

    // Functional cyclic permutation nxt[p] and preceding character last_ch[p]
    let mut nxt = vec![0usize; n];
    let mut last_ch = vec![0u8; n];
    for &(l, r) in &factors {
        for p in l..r - 1 {
            nxt[p] = p + 1;
        }
        nxt[r - 1] = l;
        last_ch[l] = s[r - 1];
        for p in l + 1..r {
            last_ch[p] = s[p - 1];
        }
    }

    // O(N log N) prefix doubling on cyclic permutation nxt
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by_key(|&p| s[p]);

    let mut rank = vec![0u32; n];
    let mut cls = 0u32;
    let mut prev_ch = s[order[0]];
    for &idx in &order {
        if s[idx] != prev_ch {
            cls += 1;
            prev_ch = s[idx];
        }
        rank[idx] = cls;
    }
    let mut num_cls = (cls + 1) as usize;
    let mut jump = nxt;
    let mut keys = vec![0u32; n];
    let mut new_rank = vec![0u32; n];
    let mut new_jump = vec![0usize; n];

    while num_cls < n {
        for p in 0..n {
            keys[p] = (rank[p] << 12) | rank[jump[p]];
        }
        order.sort_unstable_by_key(|&p| keys[p]);
        cls = 0;
        let mut prev_k = keys[order[0]];
        for &idx in &order {
            let k_val = keys[idx];
            if k_val != prev_k {
                cls += 1;
                prev_k = k_val;
            }
            new_rank[idx] = cls;
        }
        std::mem::swap(&mut rank, &mut new_rank);
        let next_cls = (cls + 1) as usize;
        if next_cls == num_cls {
            break;
        }
        num_cls = next_cls;
        for p in 0..n {
            new_jump[p] = jump[jump[p]];
        }
        std::mem::swap(&mut jump, &mut new_jump);
    }

    let mut out = Vec::with_capacity(n + 24);
    let hdr = format!("{}\n", factors.len());
    out.extend_from_slice(hdr.as_bytes());
    for &p in &order {
        out.push(last_ch[p]);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
