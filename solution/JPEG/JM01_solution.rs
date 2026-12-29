use std::io::{self, Read, Write};

const MOD: i64 = 1_000_000_007;

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i32(&mut self) -> i32 {
        let b = self.buf;
        let n = b.len();
        let mut i = self.pos;
        while i < n && b[i] <= b' ' {
            i += 1;
        }
        let mut neg = false;
        if i < n && b[i] == b'-' {
            neg = true;
            i += 1;
        }
        let mut v = 0i32;
        while i < n && b[i] > b' ' {
            v = v * 10 + (b[i] - b'0') as i32;
            i += 1;
        }
        self.pos = i;
        if neg { -v } else { v }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let br = sc.next_i32() as usize;
    let bc = sc.next_i32() as usize;
    let _k = sc.next_i32() as usize;

    let n_blk = br * bc;
    let mut coeffs = vec![0i32; n_blk * 64];
    for c in coeffs.iter_mut() {
        *c = sc.next_i32();
    }

    // Algebraic D4 reduction in a single raw byte scan over remaining ops:
    // Every op decomposes into Z (=ROT180, central), T (=TRANSPOSE), H (=FLIPH)
    // with H*T = Z*T*H. Unique characters across op names: H, V, A, 9, 1, 2.
    let mut z = 0u8;
    let mut t = 0u8;
    let mut nh = 0u8;
    for &b in &input[sc.pos..] {
        match b {
            b'H' => {
                nh ^= 1;
            }
            b'V' => {
                z ^= 1;
                nh ^= 1;
            }
            b'A' => {
                z ^= nh;
                t ^= 1;
            }
            b'9' => {
                z ^= nh;
                t ^= 1;
                nh ^= 1;
            }
            b'1' => {
                z ^= 1;
            }
            b'2' => {
                z ^= 1 ^ nh;
                t ^= 1;
                nh ^= 1;
            }
            _ => {}
        }
    }

    let fh = (z ^ nh) as usize;
    let fv = z as usize;
    let tr = t != 0;
    let (br2, bc2) = if tr { (bc, br) } else { (br, bc) };

    let mut w64 = [0i64; 64];
    for u0 in 0..8 {
        for v0 in 0..8 {
            let (u, v) = if tr { (v0, u0) } else { (u0, v0) };
            let mut wt = (u * 8 + v + 1) as i64;
            if ((fv * u + fh * v) & 1) != 0 {
                wt = -wt;
            }
            w64[u0 * 8 + v0] = wt;
        }
    }

    let mut total: i64 = 0;
    for r in 0..br {
        for c in 0..bc {
            let (r1, c1) = if tr { (c, r) } else { (r, c) };
            let r2 = if fv != 0 { br2 - 1 - r1 } else { r1 };
            let c2 = if fh != 0 { bc2 - 1 - c1 } else { c1 };
            let bw = (r2 * bc2 + c2 + 1) as i64;
            let off = (r * bc + c) * 64;
            let blk = &coeffs[off..off + 64];
            let mut s: i64 = 0;
            for i in 0..64 {
                s += w64[i] * blk[i] as i64;
            }
            total += bw * s;
        }
    }
    let h = total.rem_euclid(MOD);

    let r1 = if fv != 0 { br2 - 1 } else { 0 };
    let c1 = if fh != 0 { bc2 - 1 } else { 0 };
    let (r0, c0) = if tr { (c1, r1) } else { (r1, c1) };
    let off0 = (r0 * bc + c0) * 64;
    let blk0 = &coeffs[off0..off0 + 64];

    let mut out = String::with_capacity(512);
    use std::fmt::Write as FmtWrite;
    let _ = writeln!(out, "{} {} {}", br2, bc2, h);
    for u in 0..8 {
        for v in 0..8 {
            if v > 0 {
                out.push(' ');
            }
            let mut val = if tr { blk0[v * 8 + u] } else { blk0[u * 8 + v] };
            if ((fv * u + fh * v) & 1) != 0 {
                val = -val;
            }
            let _ = write!(out, "{}", val);
        }
        out.push('\n');
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
