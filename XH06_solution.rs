use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::io::{self, Read};

const EMPTY: u32 = u32::MAX;

struct FastMap {
    keys: Vec<u32>,
    vals: Vec<u64>,
    mask: usize,
    len: usize,
}

impl FastMap {
    fn with_capacity(cap: usize) -> Self {
        let size = cap.max(16).next_power_of_two();
        Self {
            keys: vec![EMPTY; size],
            vals: vec![0; size],
            mask: size - 1,
            len: 0,
        }
    }

    #[inline(always)]
    fn hash(k: u32) -> usize {
        (k.wrapping_mul(0x9E37_79B1) ^ (k >> 16)) as usize
    }

    fn grow(&mut self) {
        let new_size = self.keys.len() * 2;
        let new_mask = new_size - 1;
        let mut new_keys = vec![EMPTY; new_size];
        let mut new_vals = vec![0u64; new_size];
        for (&k, &v) in self.keys.iter().zip(self.vals.iter()) {
            if k != EMPTY {
                let mut idx = Self::hash(k) & new_mask;
                while new_keys[idx] != EMPTY {
                    idx = (idx + 1) & new_mask;
                }
                new_keys[idx] = k;
                new_vals[idx] = v;
            }
        }
        self.keys = new_keys;
        self.vals = new_vals;
        self.mask = new_mask;
    }

    #[inline]
    fn insert_min(&mut self, key: u32, val: u64) -> bool {
        if (self.len + 1) * 10 >= self.keys.len() * 7 {
            self.grow();
        }
        let mut idx = Self::hash(key) & self.mask;
        loop {
            let k = self.keys[idx];
            if k == EMPTY {
                self.keys[idx] = key;
                self.vals[idx] = val;
                self.len += 1;
                return true;
            }
            if k == key {
                if val < self.vals[idx] {
                    self.vals[idx] = val;
                    return true;
                }
                return false;
            }
            idx = (idx + 1) & self.mask;
        }
    }

    #[inline]
    fn get(&self, key: u32) -> u64 {
        let mut idx = Self::hash(key) & self.mask;
        loop {
            let k = self.keys[idx];
            if k == key {
                return self.vals[idx];
            }
            if k == EMPTY {
                return u64::MAX;
            }
            idx = (idx + 1) & self.mask;
        }
    }

    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    #[inline]
    fn iter(&self) -> impl Iterator<Item = (u32, u64)> + '_ {
        self.keys
            .iter()
            .zip(self.vals.iter())
            .filter_map(|(&k, &v)| if k != EMPTY { Some((k, v)) } else { None })
    }
}

#[derive(Eq, PartialEq)]
struct Node {
    f: u64,
    g: u64,
    packed: u32,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .cmp(&self.f)
            .then_with(|| self.g.cmp(&other.g))
            .then_with(|| self.packed.cmp(&other.packed))
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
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
    let Some(n_str) = it.next() else { return };

    let n: usize = n_str.parse().unwrap();
    let mut c0: u64 = it.next().unwrap().parse().unwrap();
    let mut c1: u64 = it.next().unwrap().parse().unwrap();
    let mut w: Vec<u64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();

    let g = gcd(c0, c1);
    c0 /= g;
    c1 /= g;

    // Spesialtilfelle 1: c0 == c1 -> Huffman i O(N log N)
    if c0 == c1 {
        let mut hq: BinaryHeap<Reverse<u64>> = w.into_iter().map(Reverse).collect();
        let mut ans = 0u64;
        while hq.len() > 1 {
            let x = hq.pop().unwrap().0 + hq.pop().unwrap().0;
            ans += x;
            hq.push(Reverse(x));
        }
        println!("{}", ans * g);
        return;
    }

    w.sort_unstable_by(|a, b| b.cmp(a));

    // Spesialtilfelle 2: like vekter -> Varn-grådig i O(N log N)
    if w[0] == w[n - 1] {
        let mut hq = BinaryHeap::with_capacity(n + 1);
        hq.push(Reverse(0u64));
        for _ in 0..(n - 1) {
            let d = hq.pop().unwrap().0;
            hq.push(Reverse(d + c0));
            hq.push(Reverse(d + c1));
        }
        let total: u64 = hq.into_iter().map(|r| r.0).sum();
        println!("{}", total * w[0] * g);
        return;
    }

    // Suffikssummer og eksakte Shannon-entropier H[r]
    let mut suf = vec![0u64; n + 1];
    for i in (0..n).rev() {
        suf[i] = suf[i + 1] + w[i];
    }

    let mut ent = vec![0.0f64; n + 1];
    for r in 0..n {
        let sr = suf[r] as f64;
        let mut sum = 0.0f64;
        for &wi in &w[r..n] {
            let wf = wi as f64;
            sum += wf * (sr / wf).ln();
        }
        ent[r] = sum;
    }

    // Finn roten rho til rho^c0 + rho^c1 = 1 med Newtons metode
    let c0_i = c0 as i32;
    let c1_i = c1 as i32;
    let mut rho = 0.8f64;
    for _ in 0..25 {
        let fval = rho.powi(c0_i) + rho.powi(c1_i) - 1.0;
        let dfval = (c0 as f64) * rho.powi(c0_i - 1) + (c1 as f64) * rho.powi(c1_i - 1);
        rho -= fval / dfval;
    }

    let inv_r1 = 1.0 / rho;
    let inv_rc0 = rho.powi(-c0_i);
    let inv_neg_ln_r = -1.0 / rho.ln();

    let r1 = rho;
    let r2 = r1 * r1;
    let r3 = r2 * r1;
    let mut p_lo = [0.0f64; 1024];
    let mut p_hi = [0.0f64; 1024];
    for a1 in 0..32 {
        for a0 in 0..32 {
            let idx = (a1 << 5) | a0;
            p_lo[idx] = (a0 as f64) + (a1 as f64) * r1;
            p_hi[idx] = (a0 as f64) * r2 + (a1 as f64) * r3;
        }
    }

    let lb_fn = |k: usize, state: usize, a0: usize| -> f64 {
        let mut rem_p = p_lo[state & 1023] + p_hi[state >> 10];
        let mut r = k;
        let mut base = 0u64;
        if state == a0 {
            let lim = k + if k + a0 < n { a0 - 1 } else { a0 };
            while r < lim && (w[r] as f64) * rem_p > (suf[r] as f64) {
                r += 1;
                rem_p -= 1.0;
            }
            if r == lim && r < n {
                base = c0 * suf[r];
                rem_p *= inv_rc0;
                while r < n && (w[r] as f64) * rem_p > (suf[r] as f64) {
                    r += 1;
                    rem_p -= 1.0;
                }
            }
        } else {
            let lim = k + a0;
            while r < lim && (w[r] as f64) * rem_p > (suf[r] as f64) {
                r += 1;
                rem_p -= 1.0;
            }
            if r == lim && r < n {
                base = suf[r];
                rem_p *= inv_r1;
                while r < n && (w[r] as f64) * rem_p > (suf[r] as f64) {
                    r += 1;
                    rem_p -= 1.0;
                }
            }
        }
        if r == n {
            return base as f64;
        }
        let val = (ent[r] - (suf[r] as f64) * rem_p.ln()) * inv_neg_ln_r;
        if val > 0.0 {
            (base as f64) + val
        } else {
            base as f64
        }
    };

    let shift0 = 5 * (c0 - 1) as usize;
    let shift1 = 5 * (c1 - 1) as usize;
    let root: u32 = (1 << 25) | (1 << 5); // T=1, state=1, k=0

    // Steg 1: Rask beam search (bredde 8) for tett initial øvre grense ub
    const BEAM: usize = 8;
    let mut ub = 1u64 << 60;
    let mut layers: Vec<Option<FastMap>> = (0..(2 * n)).map(|_| None).collect();
    let mut root_layer = FastMap::with_capacity(16);
    root_layer.insert_min(root, 0);
    layers[1] = Some(root_layer);

    let mut cand: Vec<(u64, u64, u32)> = Vec::with_capacity(64);
    let mut items: Vec<(u32, u64)> = Vec::with_capacity(BEAM);

    for s in 1..(2 * n) {
        let Some(layer) = layers[s].take() else {
            continue;
        };

        items.clear();
        if layer.len() > BEAM {
            cand.clear();
            for (packed, cost) in layer.iter() {
                let k = (packed & 31) as usize;
                let state = ((packed >> 5) & 0xF_FFFF) as usize;
                let f = (cost as f64) + lb_fn(k, state, state & 31);
                cand.push((f.to_bits(), cost, packed));
            }
            cand.select_nth_unstable(BEAM);
            for &(_, cost, packed) in &cand[..BEAM] {
                items.push((packed, cost));
            }
        } else {
            for (packed, cost) in layer.iter() {
                items.push((packed, cost));
            }
        }

        for &(packed, cost) in &items {
            if cost >= ub {
                continue;
            }
            let k = (packed & 31) as usize;
            let state = ((packed >> 5) & 0xF_FFFF) as usize;
            let t = (packed >> 25) as usize;
            let a0 = state & 31;
            let max_m = n - t;

            let mut nstate = state - 1;
            if nstate != 0 {
                let nk = k + 1;
                let mut ncost = cost;
                if (nstate & 31) == 0 {
                    let sk1 = suf[nk];
                    while (nstate & 31) == 0 {
                        nstate >>= 5;
                        ncost += sk1;
                    }
                }
                if ncost < ub {
                    let npacked = ((t as u32) << 25) | ((nstate as u32) << 5) | (nk as u32);
                    layers[s + 1]
                        .get_or_insert_with(|| FastMap::with_capacity(32))
                        .insert_min(npacked, ncost);
                }
            }

            if a0 <= max_m {
                let mut nstate = (state >> 5) + (a0 << shift0) + (a0 << shift1);
                let mut ncost = cost + suf[k];
                if a0 == max_m {
                    let mut rem_k = k;
                    let mut st = nstate;
                    while st != 0 {
                        rem_k += st & 31;
                        st >>= 5;
                        if st != 0 {
                            ncost += suf[rem_k];
                        }
                    }
                    if ncost < ub {
                        ub = ncost;
                    }
                } else {
                    if (nstate & 31) == 0 {
                        let sk = suf[k];
                        while (nstate & 31) == 0 {
                            nstate >>= 5;
                            ncost += sk;
                        }
                    }
                    if ncost < ub {
                        let nt = t + a0;
                        let npacked = ((nt as u32) << 25) | ((nstate as u32) << 5) | (k as u32);
                        layers[s + a0]
                            .get_or_insert_with(|| FastMap::with_capacity(32))
                            .insert_min(npacked, ncost);
                    }
                }
            }
        }
    }

    // Steg 2: Eksakt A* beskjært mot ub
    let mut ub_thresh_bits = ((ub as f64) - 0.999).max(0.0).to_bits();
    let mut best_g = FastMap::with_capacity(1024);
    best_g.insert_min(root, 0);

    let mut pq = BinaryHeap::with_capacity(1024);
    pq.push(Node {
        f: lb_fn(0, 1, 1).to_bits(),
        g: 0,
        packed: root,
    });

    while let Some(node) = pq.pop() {
        if node.f >= ub_thresh_bits {
            break;
        }
        if node.g > best_g.get(node.packed) {
            continue;
        }

        let cost = node.g;
        let packed = node.packed;
        let k = (packed & 31) as usize;
        let state = ((packed >> 5) & 0xF_FFFF) as usize;
        let t = (packed >> 25) as usize;
        let a0 = state & 31;
        let max_m = n - t;

        // Overgang 1: gjør én node på gjeldende nivå til blad
        let mut nstate = state - 1;
        if nstate != 0 {
            let nk = k + 1;
            let mut ncost = cost;
            if (nstate & 31) == 0 {
                let sk1 = suf[nk];
                while (nstate & 31) == 0 {
                    nstate >>= 5;
                    ncost += sk1;
                }
            }
            if ncost < ub {
                let npacked = ((t as u32) << 25) | ((nstate as u32) << 5) | (nk as u32);
                if best_g.insert_min(npacked, ncost) {
                    let nf = ((ncost as f64) + lb_fn(nk, nstate, nstate & 31)).to_bits();
                    if nf < ub_thresh_bits {
                        pq.push(Node {
                            f: nf,
                            g: ncost,
                            packed: npacked,
                        });
                    }
                }
            }
        }

        // Overgang 2: utvid alle gjenværende a0 noder
        if a0 <= max_m {
            let mut nstate = (state >> 5) + (a0 << shift0) + (a0 << shift1);
            let mut ncost = cost + suf[k];
            if a0 == max_m {
                let mut rem_k = k;
                let mut st = nstate;
                while st != 0 {
                    rem_k += st & 31;
                    st >>= 5;
                    if st != 0 {
                        ncost += suf[rem_k];
                    }
                }
                if ncost < ub {
                    ub = ncost;
                    ub_thresh_bits = ((ub as f64) - 0.999).max(0.0).to_bits();
                }
            } else {
                if (nstate & 31) == 0 {
                    let sk = suf[k];
                    while (nstate & 31) == 0 {
                        nstate >>= 5;
                        ncost += sk;
                    }
                }
                if ncost < ub {
                    let nt = t + a0;
                    let npacked = ((nt as u32) << 25) | ((nstate as u32) << 5) | (k as u32);
                    if best_g.insert_min(npacked, ncost) {
                        let nf = ((ncost as f64) + lb_fn(k, nstate, nstate & 31)).to_bits();
                        if nf < ub_thresh_bits {
                            pq.push(Node {
                                f: nf,
                                g: ncost,
                                packed: npacked,
                            });
                        }
                    }
                }
            }
        }
    }

    println!("{}", ub * g);
}
