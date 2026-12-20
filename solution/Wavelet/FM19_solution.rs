use std::cmp::Reverse;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let b = self.bytes;
        let len = b.len();
        while self.pos < len && b[self.pos] <= b' ' {
            self.pos += 1;
        }
        let neg = if self.pos < len && b[self.pos] == b'-' {
            self.pos += 1;
            true
        } else {
            false
        };
        let mut val = 0i64;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    if buf.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&buf);
    let n = sc.next_i64() as usize;
    let levels = sc.next_i64() as usize;
    let p = sc.next_i64() as i128;

    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_i64());
    }

    let mut d_energies = vec![0i128; levels];
    let mut m = n;
    for slot in d_energies.iter_mut() {
        let half = m >> 1;
        let mut ed = 0i128;
        for i in 0..half {
            let ev = a[i << 1];
            let od = a[(i << 1) | 1];
            let d = (ev - od) as i128;
            ed += d * d;
            a[i] = (ev + od) >> 1;
        }
        *slot = ed;
        m = half;
    }

    let ea: i128 = a[..m].iter().map(|&v| (v as i128) * (v as i128)).sum();
    let mut bands: Vec<(String, i128, usize)> = Vec::with_capacity(levels + 1);
    bands.push((format!("A{}", levels), ea, 0));
    let mut tot = ea;
    for step in 0..levels {
        let lv_num = levels - step;
        let e = d_energies[lv_num - 1];
        tot += e;
        bands.push((format!("D{}", lv_num), e, step + 1));
    }

    if tot == 0 {
        io::stdout().write_all(b"0\nNONE\n").unwrap();
        return;
    }

    bands.sort_by_key(|b| (Reverse(b.1), b.2));
    let target = p * tot;
    let mut cum = 0i128;
    let mut chosen = Vec::with_capacity(levels + 1);
    for (name, e, _) in &bands {
        cum += *e;
        chosen.push(name.as_str());
        if 100 * cum >= target {
            break;
        }
    }

    let out = format!("{}\n{}\n", chosen.len(), chosen.join(" "));
    io::stdout().write_all(out.as_bytes()).unwrap();
}

