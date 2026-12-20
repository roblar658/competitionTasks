use std::collections::HashMap;
use std::io::{self, Read};

#[derive(Clone)]
struct CtxNode {
    mask: u32,
    u_tot: u32,
    t_tot: u32,
    cnt: [u32; 26],
}

impl CtxNode {
    fn new() -> Self {
        Self {
            mask: 0,
            u_tot: 0,
            t_tot: 0,
            cnt: [0u32; 26],
        }
    }

    #[inline(always)]
    fn add_sym(&mut self, ch: usize, bit: u32) {
        if (self.mask & bit) == 0 {
            self.mask |= bit;
            self.u_tot += 1;
        }
        self.t_tot += 1;
        self.cnt[ch] += 1;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(k_s) = it.next() else { return };
    let k: usize = k_s.parse().unwrap();
    let s_bytes = it.next().unwrap().as_bytes();
    let n = s_bytes.len();

    const MOD: u64 = 1_000_000_007;
    const MUL: u64 = 1_000_003;

    let mut log2_tbl = vec![0.0f64; n + 28];
    for x in 1..log2_tbl.len() {
        log2_tbl[x] = (x as f64).log2();
    }

    // Rolling context tables + bitmask exclusion fast paths (matching Python winner V16 cand#1)
    let mut ctx0 = CtxNode::new();
    let mut ctx1: Vec<Option<CtxNode>> = vec![None; 26];
    let mut ctx2: Vec<Option<CtxNode>> = vec![None; 676];
    let mut ctx3: HashMap<u32, CtxNode> = HashMap::new();
    let mut ctx4: HashMap<u32, CtxNode> = HashMap::new();

    let mut escapes: u64 = 0;
    let mut bits: f64 = 0.0;
    let mut h: u64 = 0;

    let mut h1: usize = 0;
    let mut h2: usize = 0;
    let mut rh: u32 = 0;
    let mut h3: u32 = 0;
    let mut h4: u32 = 0;

    for (i, &b) in s_bytes.iter().enumerate() {
        let ch = (b - b'a') as usize;
        let bit = 1u32 << ch;
        let max_ord = k.min(i);
        let mut excluded: u32 = 0;
        let mut coded = false;

        for ord in (0..=max_ord).rev() {
            let node_opt: Option<&CtxNode> = match ord {
                0 => Some(&ctx0),
                1 => ctx1[h1].as_ref(),
                2 => ctx2[h2].as_ref(),
                3 => ctx3.get(&h3),
                _ => ctx4.get(&h4),
            };
            let Some(node) = node_opt else { continue };
            let mask = node.mask;
            if mask == 0 {
                continue;
            }

            if excluded == 0 {
                let u = node.u_tot as u64;
                let t = node.t_tot as u64;
                let den = t + u;
                if (mask & bit) != 0 {
                    let num = node.cnt[ch] as u64;
                    bits += log2_tbl[den as usize] - log2_tbl[num as usize];
                    h = (h * MUL + num) % MOD;
                    h = (h * MUL + den) % MOD;
                    coded = true;
                    break;
                } else {
                    escapes += 1;
                    bits += log2_tbl[den as usize] - log2_tbl[u as usize];
                    h = (h * MUL + u) % MOD;
                    h = (h * MUL + den) % MOD;
                    excluded = mask;
                }
            } else {
                let avail = mask & !excluded;
                if avail == 0 {
                    continue;
                }
                let (u, t) = if avail == mask {
                    (node.u_tot as u64, node.t_tot as u64)
                } else {
                    let u_cnt = avail.count_ones() as u64;
                    let excl_part = mask & excluded;
                    let t_sum = if u_cnt <= excl_part.count_ones() as u64 {
                        let mut acc = 0u64;
                        let mut m = avail;
                        while m != 0 {
                            let c = m.trailing_zeros() as usize;
                            acc += node.cnt[c] as u64;
                            m &= m - 1;
                        }
                        acc
                    } else {
                        let mut acc = node.t_tot as u64;
                        let mut m = excl_part;
                        while m != 0 {
                            let c = m.trailing_zeros() as usize;
                            acc -= node.cnt[c] as u64;
                            m &= m - 1;
                        }
                        acc
                    };
                    (u_cnt, t_sum)
                };

                let den = t + u;
                if (avail & bit) != 0 {
                    let num = node.cnt[ch] as u64;
                    bits += log2_tbl[den as usize] - log2_tbl[num as usize];
                    h = (h * MUL + num) % MOD;
                    h = (h * MUL + den) % MOD;
                    coded = true;
                    break;
                } else {
                    escapes += 1;
                    bits += log2_tbl[den as usize] - log2_tbl[u as usize];
                    h = (h * MUL + u) % MOD;
                    h = (h * MUL + den) % MOD;
                    excluded |= mask;
                }
            }
        }

        if !coded {
            let rem = (26 - excluded.count_ones()) as u64;
            bits += log2_tbl[rem as usize];
            h = (h * MUL + 1) % MOD;
            h = (h * MUL + rem) % MOD;
        }

        ctx0.add_sym(ch, bit);
        if max_ord >= 1 {
            ctx1[h1].get_or_insert_with(CtxNode::new).add_sym(ch, bit);
            if max_ord >= 2 {
                ctx2[h2].get_or_insert_with(CtxNode::new).add_sym(ch, bit);
                if max_ord >= 3 {
                    ctx3.entry(h3).or_insert_with(CtxNode::new).add_sym(ch, bit);
                    if max_ord >= 4 {
                        ctx4.entry(h4).or_insert_with(CtxNode::new).add_sym(ch, bit);
                    }
                }
            }
        }

        if k >= 3 {
            rh = ((rh << 5) | (ch as u32)) & 0xF_FFFF;
            h3 = rh & 0x7FFF;
            h4 = rh;
        }
        h2 = h1 * 26 + ch;
        h1 = ch;
    }

    println!("{} {:.4} {}", escapes, bits, h);
}
