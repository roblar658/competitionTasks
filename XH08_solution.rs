use std::io::{self, Read, Write};

const NONE: u8 = u8::MAX;
const RAW5: [[u8; 5]; 26] = [
    *b"00000", *b"00001", *b"00010", *b"00011", *b"00100",
    *b"00101", *b"00110", *b"00111", *b"01000", *b"01001",
    *b"01010", *b"01011", *b"01100", *b"01101", *b"01110",
    *b"01111", *b"10000", *b"10001", *b"10010", *b"10011",
    *b"10100", *b"10101", *b"10110", *b"10111", *b"11000",
    *b"11001",
];

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut start = 0;
    let mut end = input.len();
    while start < end && input[start].is_ascii_whitespace() {
        start += 1;
    }
    while end > start && input[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let s = &input[start..end];
    if s.is_empty() {
        return;
    }

    let mut parent = [NONE; 53];
    let mut bit_byte = [0u8; 53];
    let mut weight = [0u32; 53];
    let mut num = [0u8; 53];
    let mut node_at = [0u8; 53];
    let mut leaf = [NONE; 26];
    let mut head = vec![NONE; s.len() + 2];

    num[0] = 52;
    node_at[52] = 0;
    head[0] = 52;
    let mut nyt: usize = 0;
    let mut n_nodes: usize = 1;

    let mut path = [0u8; 26];
    let mut out = Vec::with_capacity(s.len() * 8 + 64);

    for &b in s {
        let idx = (b - b'a') as usize;
        let node = leaf[idx];
        let mut u: usize;

        if node != NONE {
            let mut pos = 26;
            let mut cur = node as usize;
            while cur != 0 {
                pos -= 1;
                path[pos] = bit_byte[cur];
                cur = parent[cur] as usize;
            }
            out.extend_from_slice(&path[pos..]);
            u = node as usize;
        } else {
            let mut pos = 26;
            let mut cur = nyt;
            while cur != 0 {
                pos -= 1;
                path[pos] = bit_byte[cur];
                cur = parent[cur] as usize;
            }
            out.extend_from_slice(&path[pos..]);
            out.extend_from_slice(&RAW5[idx]);

            let old_nyt = nyt;
            let k = num[old_nyt] as usize;
            let leaf_id = n_nodes;
            let new_nyt = n_nodes + 1;
            n_nodes += 2;

            leaf[idx] = leaf_id as u8;
            parent[leaf_id] = old_nyt as u8;
            bit_byte[leaf_id] = b'1';
            weight[leaf_id] = 1;
            num[leaf_id] = (k - 1) as u8;
            node_at[k - 1] = leaf_id as u8;

            parent[new_nyt] = old_nyt as u8;
            bit_byte[new_nyt] = b'0';
            num[new_nyt] = (k - 2) as u8;
            node_at[k - 2] = new_nyt as u8;

            weight[old_nyt] = 1;
            head[0] = (k - 2) as u8;
            if head[1] == NONE {
                head[1] = k as u8;
            }

            nyt = new_nyt;
            u = parent[old_nyt] as usize;
        }

        while u != NONE as usize {
            let wu = weight[u] as usize;
            let wn = wu + 1;
            let h = head[wu] as usize;
            let v = node_at[h] as usize;
            let pu = parent[u] as usize;

            if v == u {
                weight[u] = wn as u32;
                let hm1 = h - 1;
                head[wu] = if weight[node_at[hm1] as usize] as usize == wu {
                    hm1 as u8
                } else {
                    NONE
                };
                if head[wn] == NONE {
                    head[wn] = h as u8;
                }
                u = pu;
            } else if v != pu {
                let nu = num[u] as usize;
                let pv = parent[v] as usize;
                parent[u] = pv as u8;
                parent[v] = pu as u8;
                bit_byte.swap(u, v);
                num[u] = h as u8;
                num[v] = nu as u8;
                node_at[h] = u as u8;
                node_at[nu] = v as u8;

                weight[u] = wn as u32;
                head[wu] = (h - 1) as u8;
                if head[wn] == NONE {
                    head[wn] = h as u8;
                }
                u = pv;
            } else {
                weight[u] = wn as u32;
                weight[pu] = wn as u32;
                head[wu] = NONE;
                if head[wn] == NONE {
                    head[wn] = h as u8;
                }
                u = parent[pu] as usize;
            }
        }
    }

    let stdout = io::stdout();
    let mut lock = stdout.lock();
    writeln!(lock, "{}", out.len()).unwrap();
    lock.write_all(&out).unwrap();
    lock.write_all(b"\n").unwrap();
}
