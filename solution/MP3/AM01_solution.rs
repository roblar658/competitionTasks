use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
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
        let neg = p < len && b[p] == b'-';
        if neg {
            p += 1;
        }
        let mut val: i64 = 0;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as i64;
            p += 1;
        }
        self.pos = p;
        if neg { -val } else { val }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let k_blocks = sc.next_i64() as usize;
    let m = sc.next_i64() as usize;
    let n_total = k_blocks * m;

    let mut x = Vec::with_capacity(n_total);
    for _ in 0..n_total {
        x.push(sc.next_i64());
    }

    let h = m / 2;
    let pm = PI / (m as f64);

    // Exact analytical TDAC single-frame aliasing SSE exploiting window symmetry
    let mut sse = 0.0f64;
    for j in 0..h {
        let j2 = m - 1 - j;
        let mut sq_sum: i64 = 0;
        let mut off = 0;
        for _ in 0..k_blocks {
            let v1 = x[off + j];
            let v2 = x[off + j2];
            sq_sum += v1 * v1 + v2 * v2;
            off += m;
        }
        let s = (pm * (j as f64 + 0.5)).sin();
        sse += (s * s) * (sq_sum as f64);
    }
    sse *= 0.5;

    // Folded length-M DCT-IV -> half-size (M/2) complex DFT for middle frame f = K / 2
    let base = (k_blocks / 2 - 1) * m;
    let xf = &x[base..base + 2 * m];

    let p2m = PI / ((2 * m) as f64);
    let mut w = vec![0.0f64; m];
    for n in 0..m {
        w[n] = (p2m * (n as f64 + 0.5)).sin();
    }

    let mut u = vec![0.0f64; m];
    let mh = m + h;
    for r in 0..h {
        u[r] = -(w[h - 1 - r] * (xf[mh + r] as f64) + w[h + r] * (xf[mh - 1 - r] as f64));
        u[h + r] = w[r] * (xf[r] as f64) - w[m - 1 - r] * (xf[m - 1 - r] as f64);
    }

    let mut ar = vec![0.0f64; h];
    let mut ai = vec![0.0f64; h];
    for j in 0..h {
        let (s, c) = (pm * (j as f64 + 0.25)).sin_cos();
        let ur = u[2 * j];
        let ui = -u[m - 1 - 2 * j];
        ar[j] = ur * c - ui * s;
        ai[j] = ur * s + ui * c;
    }

    let mut wc = vec![0.0f64; h];
    let mut ws = vec![0.0f64; h];
    let tau_h = 2.0 * PI / (h as f64);
    for t in 0..h {
        let (s, c) = (tau_h * (t as f64)).sin_cos();
        wc[t] = c;
        ws[t] = s;
    }

    let mut out_x = vec![0i64; m];
    for idx in 0..h {
        let mut sr = 0.0f64;
        let mut si = 0.0f64;
        let mut t = 0usize;
        for j in 0..h {
            let cr = wc[t];
            let ci = ws[t];
            sr += ar[j] * cr - ai[j] * ci;
            si += ar[j] * ci + ai[j] * cr;
            t += idx;
            if t >= h {
                t -= h;
            }
        }
        let (ps, pc) = (pm * (idx as f64)).sin_cos();
        let zr = sr * pc - si * ps;
        let zi = sr * ps + si * pc;
        out_x[2 * idx] = zr.round() as i64;
        out_x[m - 1 - 2 * idx] = zi.round() as i64;
    }

    let mut out = String::with_capacity(m * 10 + 32);
    let _ = writeln!(out, "{} 0", sse.round() as i64);
    for (i, &val) in out_x.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let _ = write!(out, "{}", val);
    }
    out.push('\n');

    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
