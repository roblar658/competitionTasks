use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let k: usize = it.next().unwrap().parse().unwrap();
    let n: usize = it.next().unwrap().parse().unwrap();

    let mut active: Vec<(usize, u8)> = Vec::with_capacity(k);
    for _ in 0..k {
        let ch = it.next().unwrap().as_bytes()[0];
        let ln: usize = it.next().unwrap().parse().unwrap();
        if ln > 0 {
            active.push((ln, ch));
        }
    }
    let bitstr = it.next().unwrap().as_bytes();
    active.sort_unstable();

    // Build canonical Huffman binary trie
    let mut c0: Vec<usize> = vec![0];
    let mut c1: Vec<usize> = vec![0];
    let mut leaf: Vec<u8> = vec![0];
    let mut code: u32 = 0;
    let mut prev_len: usize = 0;
    for (idx, &(ln, ch)) in active.iter().enumerate() {
        if idx == 0 {
            code = 0;
        } else {
            code = (code + 1) << (ln - prev_len);
        }
        prev_len = ln;
        let mut cur = 0usize;
        for b in (0..ln).rev() {
            let bit = (code >> b) & 1;
            let child = if bit == 1 { c1[cur] } else { c0[cur] };
            let nxt = if child != 0 {
                child
            } else {
                let id = c0.len();
                if bit == 1 {
                    c1[cur] = id;
                } else {
                    c0[cur] = id;
                }
                c0.push(0);
                c1.push(0);
                leaf.push(0);
                id
            };
            cur = nxt;
        }
        leaf[cur] = ch;
    }

    // Compress to internal states and build 8-bit multi-symbol DFA via doubling DP
    let mut id_map = vec![usize::MAX; c0.len()];
    let mut int_nodes = Vec::new();
    for u in 0..c0.len() {
        if leaf[u] == 0 {
            id_map[u] = int_nodes.len();
            int_nodes.push(u);
        }
    }
    let num_s = int_nodes.len();
    let mut nxt_t: Vec<Vec<i32>> = vec![vec![-1; 2]; num_s];
    let mut out_t: Vec<Vec<Vec<u8>>> = vec![vec![Vec::new(); 2]; num_s];
    for (si, &u) in int_nodes.iter().enumerate() {
        for (bit, chd) in [(0usize, c0[u]), (1usize, c1[u])] {
            if chd != 0 {
                if leaf[chd] != 0 {
                    nxt_t[si][bit] = 0;
                    out_t[si][bit].push(leaf[chd]);
                } else {
                    nxt_t[si][bit] = id_map[chd] as i32;
                }
            }
        }
    }

    let mut width = 2usize;
    for _ in 0..3 {
        let nw = width * width;
        let mut nnxt = vec![vec![-1i32; nw]; num_s];
        let mut nout = vec![vec![Vec::new(); nw]; num_s];
        for si in 0..num_s {
            for a in 0..width {
                let mid = nxt_t[si][a];
                if mid >= 0 {
                    let mid_u = mid as usize;
                    let base = a * width;
                    for b in 0..width {
                        let dst = nxt_t[mid_u][b];
                        if dst >= 0 {
                            nnxt[si][base + b] = dst;
                            let oa = &out_t[si][a];
                            let ob = &out_t[mid_u][b];
                            let mut comb = Vec::with_capacity(oa.len() + ob.len());
                            comb.extend_from_slice(oa);
                            comb.extend_from_slice(ob);
                            nout[si][base + b] = comb;
                        }
                    }
                }
            }
        }
        nxt_t = nnxt;
        out_t = nout;
        width = nw;
    }

    let mut out = Vec::with_capacity(n + 1);
    let full_bytes = bitstr.len() >> 3;
    let mut st = 0usize;
    for bi in 0..full_bytes {
        let off = bi << 3;
        let mut byte_val = 0usize;
        for j in 0..8 {
            byte_val = (byte_val << 1) | usize::from(bitstr[off + j] == b'1');
        }
        out.extend_from_slice(&out_t[st][byte_val]);
        st = nxt_t[st][byte_val] as usize;
    }

    let mut u = int_nodes[st];
    for &b in &bitstr[full_bytes << 3..] {
        u = if b == b'1' { c1[u] } else { c0[u] };
        if leaf[u] != 0 {
            out.push(leaf[u]);
            u = 0;
        }
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
