use std::f64::consts::PI;
use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut neg = false;
        if self.pos < len && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        if neg { -val } else { val }
    }
}

struct FftPlan {
    n: usize,
    bitrev: Vec<usize>,
    fwd_r: Vec<f64>,
    fwd_i: Vec<f64>,
    inv_r: Vec<f64>,
    inv_i: Vec<f64>,
}

impl FftPlan {
    fn new(n: usize) -> Self {
        let mut bitrev = vec![0usize; n];
        let mut j = 0usize;
        for i in 1..n {
            let mut bit = n >> 1;
            while (j & bit) != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j ^= bit;
            bitrev[i] = j;
        }
        let mut fwd_r = vec![0.0f64; n];
        let mut fwd_i = vec![0.0f64; n];
        let mut inv_r = vec![0.0f64; n];
        let mut inv_i = vec![0.0f64; n];
        let mut half = 1usize;
        while half < n {
            let ang = PI / (half as f64);
            for k in 0..half {
                let (s, c) = (ang * (k as f64)).sin_cos();
                fwd_r[half + k] = c;
                fwd_i[half + k] = -s;
                inv_r[half + k] = c;
                inv_i[half + k] = s;
            }
            half <<= 1;
        }
        Self {
            n,
            bitrev,
            fwd_r,
            fwd_i,
            inv_r,
            inv_i,
        }
    }

    fn transform(&self, re: &mut [f64], im: &mut [f64], invert: bool) {
        let n = self.n;
        for i in 0..n {
            let j = self.bitrev[i];
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let (rr, ri) = if invert {
            (&self.inv_r, &self.inv_i)
        } else {
            (&self.fwd_r, &self.fwd_i)
        };
        let mut len = 2usize;
        while len <= n {
            let half = len >> 1;
            let wr = &rr[half..len];
            let wi = &ri[half..len];
            let mut i = 0;
            while i < n {
                for k in 0..half {
                    let u_r = re[i + k];
                    let u_i = im[i + k];
                    let vr = re[i + k + half];
                    let vi = im[i + k + half];
                    let cr = wr[k];
                    let ci = wi[k];
                    let tr = vr * cr - vi * ci;
                    let ti = vr * ci + vi * cr;
                    re[i + k] = u_r + tr;
                    im[i + k] = u_i + ti;
                    re[i + k + half] = u_r - tr;
                    im[i + k + half] = u_i - ti;
                }
                i += len;
            }
            len <<= 1;
        }
    }
}

fn fft2d(re: &mut [f64], im: &mut [f64], r: usize, c: usize, pr: &FftPlan, pc: &FftPlan, invert: bool) {
    for i in 0..r {
        let off = i * c;
        pc.transform(&mut re[off..off + c], &mut im[off..off + c], invert);
    }
    let mut cr = vec![0.0f64; r];
    let mut ci = vec![0.0f64; r];
    for j in 0..c {
        for i in 0..r {
            cr[i] = re[i * c + j];
            ci[i] = im[i * c + j];
        }
        pr.transform(&mut cr, &mut ci, invert);
        for i in 0..r {
            re[i * c + j] = cr[i];
            im[i * c + j] = ci[i];
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.iter().all(|&b| b <= b' ') {
        return;
    }
    let mut sc = Scanner::new(&input);
    let r = sc.next_i64() as usize;
    let c = sc.next_i64() as usize;
    let n = r * c;

    // Pack Z = A + i * B into one complex 2D array
    let mut re = Vec::with_capacity(n);
    let mut im = Vec::with_capacity(n);
    for _ in 0..n {
        re.push(sc.next_i64() as f64);
    }
    for _ in 0..n {
        im.push(sc.next_i64() as f64);
    }

    let pr = FftPlan::new(r);
    let pc = FftPlan::new(c);
    fft2d(&mut re, &mut im, r, c, &pr, &pc, false);

    // Extract conj(FA) * FB = -0.25i * (conj(Z[r,c]) + Z[-r,-c]) * (Z[r,c] - conj(Z[-r,-c]))
    let mut out_r = vec![0.0f64; n];
    let mut out_i = vec![0.0f64; n];
    let r_mask = r - 1;
    let c_mask = c - 1;
    for i in 0..r {
        let ni = (r - i) & r_mask;
        let row_off = i * c;
        let nrow_off = ni * c;
        for j in 0..c {
            let nj = (c - j) & c_mask;
            let zr = re[row_off + j];
            let zi = im[row_off + j];
            let nr = re[nrow_off + nj];
            let ni_im = im[nrow_off + nj];

            // FA = ((zr + nr) + i*(zi - ni_im)) / 2
            // FB = ((zi + ni_im) + i*(nr - zr)) / 2
            // conj(FA) * FB * 4:
            let far = zr + nr;
            let fai = zi - ni_im;
            let fbr = zi + ni_im;
            let fbi = nr - zr;
            out_r[row_off + j] = far * fbr + fai * fbi;
            out_i[row_off + j] = far * fbi - fai * fbr;
        }
    }

    fft2d(&mut out_r, &mut out_i, r, c, &pr, &pc, true);

    let mut best_r = 0usize;
    let mut best_c = 0usize;
    let mut best_v = f64::NEG_INFINITY;
    for i in 0..r {
        let off = i * c;
        for j in 0..c {
            let v = out_r[off + j];
            if v > best_v {
                best_v = v;
                best_r = i;
                best_c = j;
            }
        }
    }
    let scaled = best_v / (4.0 * (n as f64));
    println!("{} {} {}", best_r, best_c, scaled.round() as i64);
}
