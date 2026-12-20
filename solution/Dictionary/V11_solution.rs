use std::collections::{BinaryHeap, HashMap};
use std::io::{self, Read, Write};

const NONE: usize = usize::MAX;
const KEY_MASK: u64 = 0x00FF_FFFF;

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline(always)]
    fn next_u32(&mut self) -> Option<u32> {
        let n = self.buf.len();
        while self.pos < n && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= n {
            return None;
        }
        let mut x = 0u32;
        while self.pos < n && self.buf[self.pos] > b' ' {
            x = x * 10 + (self.buf[self.pos] - b'0') as u32;
            self.pos += 1;
        }
        Some(x)
    }
}

#[inline(always)]
fn push_u32(out: &mut Vec<u8>, mut x: u32) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 10];
    let mut i = 10;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

#[inline(always)]
fn pack_heap(cnt: u32, key: u32) -> u64 {
    ((cnt as u64) << 24) | (KEY_MASK - key as u64)
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 19);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let Some(n_u) = sc.next_u32() else { return };
    let n = n_u as usize;
    let k = sc.next_u32().unwrap() as usize;

    let mut val = Vec::with_capacity(n);
    for _ in 0..n {
        val.push(sc.next_u32().unwrap());
    }

    let mut prev: Vec<usize> = (0..n).map(|i| if i == 0 { NONE } else { i - 1 }).collect();
    let mut nxt: Vec<usize> = (0..n).map(|i| if i + 1 == n { NONE } else { i + 1 }).collect();

    // True lazy decrease-key BPE (matching Python winner V11 cand#3)
    let mut pair_cnt: HashMap<u32, u32> = HashMap::with_capacity(1024);
    let mut pair_pos: HashMap<u32, Vec<usize>> = HashMap::with_capacity(1024);

    for i in 0..n.saturating_sub(1) {
        let key = (val[i] << 12) | val[i + 1];
        *pair_cnt.entry(key).or_insert(0) += 1;
        pair_pos.entry(key).or_default().push(i);
    }

    let mut heap: BinaryHeap<u64> = BinaryHeap::with_capacity(pair_cnt.len() * 2);
    for (&key, &c) in &pair_cnt {
        if c >= 2 {
            heap.push(pack_heap(c, key));
        }
    }

    let mut next_id: u32 = 1000;
    let mut merges: Vec<(u32, u32, u32)> = Vec::with_capacity(k);
    let mut cur_len = n;
    let mut new_keys: Vec<u32> = Vec::new();

    while merges.len() < k {
        let mut best_key = u32::MAX;
        while let Some(entry) = heap.pop() {
            let c = (entry >> 24) as u32;
            let key = (KEY_MASK - (entry & KEY_MASK)) as u32;
            let cur = pair_cnt.get(&key).copied().unwrap_or(0);
            if cur == c {
                if cur >= 2 {
                    best_key = key;
                    break;
                }
            } else if cur >= 2 && cur < c {
                heap.push(pack_heap(cur, key));
            }
        }
        if best_key == u32::MAX {
            break;
        }

        let a = best_key >> 12;
        let b = best_key & 0xFFF;
        let mut positions = pair_pos.remove(&best_key).unwrap_or_default();
        if positions.len() > 1 {
            positions.sort_unstable();
        }

        let new_id = next_id;
        next_id += 1;
        merges.push((a, b, new_id));

        new_keys.clear();
        let new_hi = new_id << 12;
        pair_cnt.insert(best_key, 0);

        for pos in positions {
            if val[pos] != a {
                continue;
            }
            let r = nxt[pos];
            if r == NONE || val[r] != b {
                continue;
            }

            let l = prev[pos];
            let rr = nxt[r];

            if l != NONE {
                let lp = (val[l] << 12) | a;
                if let Some(cnt) = pair_cnt.get_mut(&lp) {
                    *cnt -= 1;
                }
            }
            if rr != NONE {
                let rp = (b << 12) | val[rr];
                if let Some(cnt) = pair_cnt.get_mut(&rp) {
                    *cnt -= 1;
                }
            }

            val[pos] = new_id;
            val[r] = u32::MAX;
            cur_len -= 1;
            nxt[pos] = rr;
            if rr != NONE {
                prev[rr] = pos;
            }

            if l != NONE {
                let nlp = (val[l] << 12) | new_id;
                let entry = pair_cnt.entry(nlp).or_insert(0);
                if *entry == 0 {
                    new_keys.push(nlp);
                }
                *entry += 1;
                pair_pos.entry(nlp).or_default().push(l);
            }
            if rr != NONE {
                let nrp = new_hi | val[rr];
                let entry = pair_cnt.entry(nrp).or_insert(0);
                if *entry == 0 {
                    new_keys.push(nrp);
                }
                *entry += 1;
                pair_pos.entry(nrp).or_default().push(pos);
            }
        }

        for &key in &new_keys {
            let c = pair_cnt[&key];
            if c >= 2 {
                heap.push(pack_heap(c, key));
            }
        }
    }

    let mut out = Vec::with_capacity(merges.len() * 16 + cur_len * 6 + 32);
    push_u32(&mut out, merges.len() as u32);
    out.push(b' ');
    push_u32(&mut out, cur_len as u32);
    out.push(b'\n');
    for (a, b, id) in merges {
        push_u32(&mut out, a);
        out.push(b' ');
        push_u32(&mut out, b);
        out.push(b' ');
        push_u32(&mut out, id);
        out.push(b'\n');
    }

    let mut idx = 0usize;
    while idx < n && val[idx] == u32::MAX {
        idx += 1;
    }
    let mut first = true;
    while idx != NONE {
        if !first {
            out.push(b' ');
        }
        first = false;
        push_u32(&mut out, val[idx]);
        idx = nxt[idx];
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
