use std::io::{self, Read};

#[derive(Clone, Copy)]
struct Node {
    cost: i64,
    s1: i64,
    s2: i64,
    leaves: u32,
}

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> Option<i64> {
        let bytes = self.bytes;
        while self.pos < bytes.len() && bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= bytes.len() {
            return None;
        }
        let mut val = 0i64;
        while self.pos < bytes.len() && bytes[self.pos].is_ascii_digit() {
            val = val * 10 + (bytes[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(val)
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let Some(n_val) = sc.next_i64() else {
        return;
    };
    let n = n_val as usize;
    let c_leaf = sc.next_i64().unwrap();
    let c_split = sc.next_i64().unwrap();

    if n == 1 {
        println!("{c_leaf} 1");
        return;
    }

    // Leser pikslene som en flat u8-vektor (0–255)
    let total_pixels = n * n;
    let mut pixels = Vec::with_capacity(total_pixels);
    for _ in 0..total_pixels {
        pixels.push(sc.next_i64().unwrap() as u8);
    }

    // Nivå 1: 2x2-blokker beregnes direkte uten 1x1-nivået
    let mut m = n >> 1;
    let split_cost_2 = c_split + (c_leaf << 2);
    let mut nodes = Vec::with_capacity(m * m);

    for rows in pixels.chunks_exact(n << 1) {
        let (row0, row1) = rows.split_at(n);
        for (p0, p1) in row0.chunks_exact(2).zip(row1.chunks_exact(2)) {
            let a = p0[0] as i64;
            let b = p0[1] as i64;
            let d = p1[0] as i64;
            let e = p1[1] as i64;

            let s1 = a + b + d + e;
            let s2 = a * a + b * b + d * d + e * e;
            let v = (s1 + 2) >> 2;
            let leaf_cost = c_leaf + s2 + v * ((v << 2) - (s1 << 1));

            let node = if leaf_cost <= split_cost_2 {
                Node {
                    cost: leaf_cost,
                    s1,
                    s2,
                    leaves: 1,
                }
            } else {
                Node {
                    cost: split_cost_2,
                    s1,
                    s2,
                    leaves: 4,
                }
            };
            nodes.push(node);
        }
    }

    // Øvrige nivåer (4x4 opp til NxN): iterativt bottom-up og in-place
    let mut shift = 2u32;
    while m > 1 {
        shift += 2;
        let half_k = 1i64 << (shift - 1);
        let mut dst = 0;

        for r in (0..m).step_by(2) {
            let row0 = r * m;
            let row1 = (r + 1) * m;
            for c in (0..m).step_by(2) {
                let n0 = nodes[row0 + c];
                let n1 = nodes[row0 + c + 1];
                let n2 = nodes[row1 + c];
                let n3 = nodes[row1 + c + 1];

                let s1 = n0.s1 + n1.s1 + n2.s1 + n3.s1;
                let s2 = n0.s2 + n1.s2 + n2.s2 + n3.s2;
                let v = (s1 + half_k) >> shift;
                let leaf_cost = c_leaf + s2 + v * ((v << shift) - (s1 << 1));
                let split_cost = c_split + n0.cost + n1.cost + n2.cost + n3.cost;

                nodes[dst] = if leaf_cost <= split_cost {
                    Node {
                        cost: leaf_cost,
                        s1,
                        s2,
                        leaves: 1,
                    }
                } else {
                    Node {
                        cost: split_cost,
                        s1,
                        s2,
                        leaves: n0.leaves + n1.leaves + n2.leaves + n3.leaves,
                    }
                };
                dst += 1;
            }
        }

        m >>= 1;
    }

    println!("{} {}", nodes[0].cost, nodes[0].leaves);
}
