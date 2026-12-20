use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s = input.trim().as_bytes();
    if s.is_empty() {
        return;
    }

    let mut raw5 = [[b'0'; 5]; 26];
    for i in 0..26 {
        for bit in 0..5 {
            raw5[i][bit] = if ((i >> (4 - bit)) & 1) == 1 { b'1' } else { b'0' };
        }
    }

    let mut parent = [-1i32; 53];
    let mut bit_byte = [0u8; 53];
    let mut weight = [0u32; 53];
    let mut num = [0usize; 53];
    let mut node_at = [0usize; 53];
    let mut leaf = [-1i32; 26];

    num[0] = 52;
    node_at[52] = 0;
    let mut nyt: usize = 0;
    let mut n_nodes: usize = 1;

    let mut path = [0u8; 26];
    let mut out = Vec::with_capacity(s.len() * 6);

    for &ch in s {
        let ci = (ch - b'a') as usize;
        let mut u: i32;
        if leaf[ci] != -1 {
            let node = leaf[ci] as usize;
            let mut pos = 26;
            let mut cur = node;
            while cur != 0 {
                pos -= 1;
                path[pos] = bit_byte[cur];
                cur = parent[cur] as usize;
            }
            out.extend_from_slice(&path[pos..]);
            u = node as i32;
        } else {
            let mut pos = 26;
            let mut cur = nyt;
            while cur != 0 {
                pos -= 1;
                path[pos] = bit_byte[cur];
                cur = parent[cur] as usize;
            }
            out.extend_from_slice(&path[pos..]);
            out.extend_from_slice(&raw5[ci]);

            let old_nyt = nyt;
            let k = num[old_nyt];
            let leaf_id = n_nodes;
            let new_nyt = n_nodes + 1;
            n_nodes += 2;

            leaf[ci] = leaf_id as i32;
            parent[leaf_id] = old_nyt as i32;
            bit_byte[leaf_id] = b'1';
            weight[leaf_id] = 1;
            num[leaf_id] = k - 1;
            node_at[k - 1] = leaf_id;

            parent[new_nyt] = old_nyt as i32;
            bit_byte[new_nyt] = b'0';
            num[new_nyt] = k - 2;
            node_at[k - 2] = new_nyt;

            weight[old_nyt] = 1;
            nyt = new_nyt;
            u = parent[old_nyt];
        }

        while u != -1 {
            let ui = u as usize;
            if ui != 0 {
                let wu = weight[ui];
                let nu = num[ui];
                let pu = parent[ui];
                let mut k = nu + 1;
                while k < 52 && weight[node_at[k]] == wu {
                    k += 1;
                }
                let mut h = k - 1;
                if h != nu {
                    let mut v = node_at[h];
                    if v as i32 == pu {
                        if h - 1 > nu {
                            h -= 1;
                            v = node_at[h];
                        } else {
                            v = ui;
                        }
                    }
                    if v != ui {
                        let pv = parent[v];
                        parent[ui] = pv;
                        parent[v] = pu;
                        bit_byte.swap(ui, v);
                        num[ui] = h;
                        num[v] = nu;
                        node_at[h] = ui;
                        node_at[nu] = v;
                    }
                }
            }
            weight[ui] += 1;
            u = parent[ui];
        }
    }

    let stdout = io::stdout();
    let mut handle = io::BufWriter::new(stdout.lock());
    writeln!(handle, "{}", out.len()).unwrap();
    handle.write_all(&out).unwrap();
    handle.write_all(b"\n").unwrap();
}
