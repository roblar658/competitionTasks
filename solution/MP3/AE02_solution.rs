use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline(always)]
    fn next_u64(&mut self) -> u64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let mut val = 0u64;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as u64;
            p += 1;
        }
        self.pos = p;
        val
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let fs = sc.next_u64();
    let n = sc.next_u64() as usize;
    let n2 = (n as u64) << 1;
    let fsm1 = fs - 1;

    const EDGES: [u64; 24] = [
        100, 200, 300, 400, 510, 630, 770, 920,
        1080, 1270, 1480, 1720, 2000, 2320, 2700, 3150,
        3700, 4400, 5300, 6400, 7700, 9500, 12000, 15500,
    ];

    let mut energies = [0u64; 24];
    let mut best_b: i32 = -1;
    let mut best_num: u128 = 0;
    let mut best_den: u128 = 1;
    let mut lo = 0usize;

    for b in 0..24 {
        let hi = (((n2 * EDGES[b] + fsm1) / fs) as usize).min(n);
        let cnt = hi - lo;
        if cnt > 0 {
            let mut e = 0u64;
            let mut mx = 0u64;
            for _ in 0..cnt {
                let v = sc.next_u64();
                e += v;
                if v > mx {
                    mx = v;
                }
            }
            energies[b] = e;
            if e > 0 {
                let num = (mx as u128) * (cnt as u128);
                let den = e as u128;
                if best_b < 0 || num * best_den > best_num * den {
                    best_b = b as i32;
                    best_num = num;
                    best_den = den;
                }
            }
            lo = hi;
        }
    }

    let g = gcd_u128(best_num, best_den);
    let mut out = String::with_capacity(320);
    for (idx, &e) in energies.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", e);
    }
    let _ = writeln!(out, "\n{} {} {}", best_b, best_num / g, best_den / g);
    io::stdout().write_all(out.as_bytes()).unwrap();
}
