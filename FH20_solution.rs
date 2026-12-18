use std::io::{self, Read};

struct Params {
    max_d: usize,
    lam: i64,
    three_lam: i64,
    four_lam: i64,
}

fn dp(
    block: &[i32],
    m: usize,
    depth: usize,
    scratch: &mut [i32],
    p: &Params,
) -> (i64, usize, usize) {
    // Hurtigvei for 2x2-blokker: unngår scratch-skriving og rekursjon ned til 1x1
    if m == 2 {
        let (a, b, u, v) = (block[0], block[1], block[2], block[3]);
        let l1 = (a.abs() + b.abs() + u.abs() + v.abs()) as i64;
        let leaf_cost = l1 + p.lam;
        if depth == p.max_d || l1 <= p.three_lam {
            return (leaf_cost, 1, depth);
        }

        let s0 = (a + b) >> 1;
        let d0 = a - b;
        let s1 = (u + v) >> 1;
        let d1 = u - v;
        let split_cost = (((s0 + s1) >> 1).abs()
            + ((d0 + d1) >> 1).abs()
            + (s0 - s1).abs()
            + (d0 - d1).abs()) as i64
            + p.four_lam;

        if split_cost < leaf_cost {
            return (split_cost, 4, depth + 1);
        }
        return (leaf_cost, 1, depth);
    }

    let l1: i64 = block.iter().map(|&v| v.abs() as i64).sum();
    let leaf_cost = l1 + p.lam;
    if depth == p.max_d || l1 <= p.three_lam {
        return (leaf_cost, 1, depth);
    }

    // Siste mulige splittenivå: barna kan ikke splittes videre, så vi summerer direkte
    if depth + 1 == p.max_d {
        let limit = l1 - p.three_lam;
        let mut split_norm = 0i64;
        for row_pair in block.chunks_exact(m << 1) {
            let (r0, r1) = row_pair.split_at(m);
            for (top, bot) in r0.chunks_exact(2).zip(r1.chunks_exact(2)) {
                let (a, b) = (top[0], top[1]);
                let (u, v) = (bot[0], bot[1]);
                let s0 = (a + b) >> 1;
                let d0 = a - b;
                let s1 = (u + v) >> 1;
                let d1 = u - v;
                split_norm += (((s0 + s1) >> 1).abs()
                    + ((d0 + d1) >> 1).abs()
                    + (s0 - s1).abs()
                    + (d0 - d1).abs()) as i64;
            }
            if split_norm >= limit {
                return (leaf_cost, 1, depth);
            }
        }
        return (split_norm + p.four_lam, 4, p.max_d);
    }

    // Sammenslått 2D S-transform rett inn i forhåndsallokert scratch-buffer
    let end = m * m;
    let quarter = end >> 2;
    let (children_buf, next_scratch) = scratch.split_at_mut(end);
    let (ll, rest) = children_buf.split_at_mut(quarter);
    let (lh, rest) = rest.split_at_mut(quarter);
    let (hl, hh) = rest.split_at_mut(quarter);

    let mut out = 0;
    for row_pair in block.chunks_exact(m << 1) {
        let (r0, r1) = row_pair.split_at(m);
        for (top, bot) in r0.chunks_exact(2).zip(r1.chunks_exact(2)) {
            let (a, b) = (top[0], top[1]);
            let (u, v) = (bot[0], bot[1]);
            let s0 = (a + b) >> 1;
            let d0 = a - b;
            let s1 = (u + v) >> 1;
            let d1 = u - v;
            ll[out] = (s0 + s1) >> 1;
            lh[out] = (d0 + d1) >> 1;
            hl[out] = s0 - s1;
            hh[out] = d0 - d1;
            out += 1;
        }
    }

    let half = m >> 1;
    let next_d = depth + 1;
    let mut split_cost = 0i64;
    let mut split_leaves = 0usize;
    let mut split_max_d = depth;
    let mut rem_lam = p.three_lam;

    for child in [&ll[..], &lh[..], &hl[..], &hh[..]] {
        let (c_cost, c_leaves, c_d) = dp(child, half, next_d, next_scratch, p);
        split_cost += c_cost;
        if split_cost + rem_lam >= leaf_cost {
            return (leaf_cost, 1, depth);
        }
        rem_lam -= p.lam;
        split_leaves += c_leaves;
        if c_d > split_max_d {
            split_max_d = c_d;
        }
    }

    (split_cost, split_leaves, split_max_d)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_ascii_whitespace();

    let n: usize = match it.next() {
        Some(s) => s.parse().unwrap(),
        None => return,
    };
    let lam: i64 = it.next().unwrap().parse().unwrap();
    let max_d: usize = it.next().unwrap().parse().unwrap();

    let matrix: Vec<i32> = it.take(n * n).map(|s| s.parse().unwrap()).collect();
    // Geometrisk sum over alle dybder: N^2 + (N/2)^2 + ... < (4/3) * N^2
    let mut scratch = vec![0i32; (4 * n * n) / 3];

    let params = Params {
        max_d,
        lam,
        three_lam: lam * 3,
        four_lam: lam * 4,
    };

    let (min_cost, leaf_count, max_leaf_depth) = dp(&matrix, n, 0, &mut scratch, &params);
    println!("{min_cost} {leaf_count} {max_leaf_depth}");
}
