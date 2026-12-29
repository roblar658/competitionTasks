use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let mut val: i64 = 0;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as i64;
            p += 1;
        }
        self.pos = p;
        val
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let t_cnt = sc.next_i64() as usize;
    let psw = sc.next_i64();

    let mut costs = Vec::with_capacity(t_cnt * 4);
    for _ in 0..t_cnt * 4 {
        costs.push(sc.next_i64() as i32);
    }

    let base_idx = (t_cnt - 1) * 4;
    let mut dp_l = costs[base_idx] as i64;
    let mut dp_s = costs[base_idx + 1] as i64 + psw;
    let mut dp_h = costs[base_idx + 2] as i64;
    let mut dp_p = costs[base_idx + 3] as i64;

    let mut bp = vec![0u8; t_cnt];
    let mut idx = base_idx;
    for t in (0..t_cnt - 1).rev() {
        idx -= 4;
        let (best_ls, b0) = if dp_l <= dp_s {
            (dp_l, 0u8)
        } else {
            (dp_s, 1u8)
        };
        let (best_hp, b1) = if dp_h <= dp_p {
            (dp_h, 0u8)
        } else {
            (dp_p, 2u8)
        };
        bp[t] = b0 | b1;
        let old_h = dp_h;
        dp_l = costs[idx] as i64 + best_ls;
        dp_s = costs[idx + 1] as i64 + psw + old_h;
        dp_h = costs[idx + 2] as i64 + best_hp;
        dp_p = costs[idx + 3] as i64 + best_ls;
    }

    const TRANS: [usize; 16] = [
        0, 4, 0, 4,
        8, 8, 8, 8,
        8, 8, 12, 12,
        0, 4, 0, 4,
    ];
    const CHARS: [u8; 4] = [b'L', b'S', b'H', b'P'];

    let mut seq = Vec::with_capacity(t_cnt + 1);
    let mut counts = [0usize; 4];
    let (cost, mut st) = if dp_l <= dp_s {
        (dp_l, 0usize)
    } else {
        (dp_s, 4usize)
    };
    seq.push(CHARS[st >> 2]);
    counts[st >> 2] += 1;

    for &code in &bp[..t_cnt - 1] {
        st = TRANS[st + code as usize];
        let s_idx = st >> 2;
        seq.push(CHARS[s_idx]);
        counts[s_idx] += 1;
    }
    seq.push(b'\n');

    let header = format!(
        "{} {} {} {} {}\n",
        cost, counts[0], counts[1], counts[2], counts[3]
    );
    let mut out = io::stdout().lock();
    out.write_all(header.as_bytes()).unwrap();
    out.write_all(&seq).unwrap();
}
