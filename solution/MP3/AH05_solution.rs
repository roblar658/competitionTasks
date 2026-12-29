use std::f64::consts::PI;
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
    fn next_i32(&mut self) -> i32 {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut sign = 1i32;
        if self.pos < len && self.bytes[self.pos] == b'-' {
            sign = -1;
            self.pos += 1;
        }
        let mut val = 0i32;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as i32;
            self.pos += 1;
        }
        val * sign
    }
}

#[inline]
fn insert_top(top: &mut Vec<(f64, usize)>, k_top: usize, v: f64, k: usize) {
    if top.len() == k_top {
        let last = top[k_top - 1];
        if v < last.0 || (v == last.0 && k > last.1) {
            return;
        }
        top.pop();
    }
    let mut pos = top.len();
    while pos > 0 {
        let prev = top[pos - 1];
        if v > prev.0 || (v == prev.0 && k < prev.1) {
            pos -= 1;
        } else {
            break;
        }
    }
    top.insert(pos, (v, k));
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&input);

    let n = sc.next_i32() as usize;
    let k_top = sc.next_i32() as usize;
    let mut x = vec![0.0f64; n];
    for xi in &mut x {
        *xi = sc.next_i32() as f64;
    }

    let m = n >> 1;
    let q = n >> 2;
    let q3 = 3 * q;

    // Quarter-symmetry sine window + direct fold into z[0..m]
    let step_w = PI / n as f64;
    let mut z = vec![0.0f64; m];
    for j in 0..q {
        let (s, c) = (step_w * (j as f64 + 0.5)).sin_cos();
        // z[q + j] = w[j]*x[j] - w[2q-1-j]*x[2q-1-j]
        z[q + j] = s * x[j] - c * x[m - 1 - j];
        // p = q - 1 - j -> 3q + p = n - 1 - j (w = s), 3q - 1 - p = 2q + j (w = c)
        let p = q - 1 - j;
        z[p] = -s * x[n - 1 - j] - c * x[m + j];
    }

    // Pre/post twiddle tw[r] = exp(-i * 2*pi * (r + 1/8) / N)
    let step_t = 2.0 * PI / n as f64;
    let mut tw_r = vec![0.0f64; q];
    let mut tw_i = vec![0.0f64; q];
    let mut re = vec![0.0f64; q];
    let mut im = vec![0.0f64; q];
    for r in 0..q {
        let (s, c) = (step_t * (r as f64 + 0.125)).sin_cos();
        let tr = c;
        let ti = -s;
        tw_r[r] = tr;
        tw_i[r] = ti;
        let zr = z[r << 1];
        let zi = z[m - 1 - (r << 1)];
        re[r] = zr * tr - zi * ti;
        im[r] = zr * ti + zi * tr;
    }

    // Precompute quarter-symmetry Q-point FFT twiddles W[0..3*Q/4]
    let q4 = q >> 2;
    let step_f = 2.0 * PI / q as f64;
    let mut wr = vec![0.0f64; q3 >> 2]; // 3*q/4
    let mut wi = vec![0.0f64; q3 >> 2];
    for k in 0..q4 {
        let (s, c) = (step_f * k as f64).sin_cos();
        wr[k] = c;
        wi[k] = -s;
        // W[k + q4] = -i * W[k] = (-s) + i*(-c)? Wait: -i*(c - i*s) = -s - i*c!
        wr[k + q4] = -s;
        wi[k + q4] = -c;
        // W[k + 2*q4] = -W[k] = -c + i*s
        wr[k + (q4 << 1)] = -c;
        wi[k + (q4 << 1)] = s;
    }

    // In-place Gentleman-Sande (DIF) Radix-4 FFT (+ final Radix-2 if odd power of 2)
    let mut size = q;
    while size >= 4 {
        let b = size >> 2;
        let st = q / size;
        if b == 1 {
            let mut base = 0;
            while base < q {
                let x0r = re[base];
                let x0i = im[base];
                let x1r = re[base + 1];
                let x1i = im[base + 1];
                let x2r = re[base + 2];
                let x2i = im[base + 2];
                let x3r = re[base + 3];
                let x3i = im[base + 3];

                let t0r = x0r + x2r;
                let t0i = x0i + x2i;
                let t1r = x0r - x2r;
                let t1i = x0i - x2i;
                let t2r = x1r + x3r;
                let t2i = x1i + x3i;
                // t3 = -i * (x1 - x3) = (x1i - x3i) - i*(x1r - x3r)
                let t3r = x1i - x3i;
                let t3i = x3r - x1r;

                re[base] = t0r + t2r;
                im[base] = t0i + t2i;
                re[base + 1] = t1r + t3r;
                im[base + 1] = t1i + t3i;
                re[base + 2] = t0r - t2r;
                im[base + 2] = t0i - t2i;
                re[base + 3] = t1r - t3r;
                im[base + 3] = t1i - t3i;
                base += 4;
            }
        } else {
            let mut base = 0;
            while base < q {
                for j in 0..b {
                    let p0 = base + j;
                    let p1 = p0 + b;
                    let p2 = p1 + b;
                    let p3 = p2 + b;

                    let x0r = re[p0];
                    let x0i = im[p0];
                    let x1r = re[p1];
                    let x1i = im[p1];
                    let x2r = re[p2];
                    let x2i = im[p2];
                    let x3r = re[p3];
                    let x3i = im[p3];

                    let t0r = x0r + x2r;
                    let t0i = x0i + x2i;
                    let t1r = x0r - x2r;
                    let t1i = x0i - x2i;
                    let t2r = x1r + x3r;
                    let t2i = x1i + x3i;
                    let t3r = x1i - x3i;
                    let t3i = x3r - x1r;

                    re[p0] = t0r + t2r;
                    im[p0] = t0i + t2i;

                    let u1r = t1r + t3r;
                    let u1i = t1i + t3i;
                    let u2r = t0r - t2r;
                    let u2i = t0i - t2i;
                    let u3r = t1r - t3r;
                    let u3i = t1i - t3i;

                    let idx1 = j * st;
                    let idx2 = idx1 << 1;
                    let idx3 = idx1 + idx2;

                    let w1r = wr[idx1];
                    let w1i = wi[idx1];
                    let w2r = wr[idx2];
                    let w2i = wi[idx2];
                    let w3r = wr[idx3];
                    let w3i = wi[idx3];

                    re[p1] = u1r * w1r - u1i * w1i;
                    im[p1] = u1r * w1i + u1i * w1r;
                    re[p2] = u2r * w2r - u2i * w2i;
                    im[p2] = u2r * w2i + u2i * w2r;
                    re[p3] = u3r * w3r - u3i * w3i;
                    im[p3] = u3r * w3i + u3i * w3r;
                }
                base += size;
            }
        }
        size = b;
    }

    if size == 2 {
        let mut base = 0;
        while base < q {
            let x0r = re[base];
            let x0i = im[base];
            let x1r = re[base + 1];
            let x1i = im[base + 1];
            re[base] = x0r + x1r;
            im[base] = x0i + x1i;
            re[base + 1] = x0r - x1r;
            im[base + 1] = x0i - x1i;
            base += 2;
        }
    }

    // Build digit-reversal map matching DIF Radix-4 (+ final Radix-2) output order
    let p_bits = q.trailing_zeros();
    let mut rev = Vec::with_capacity(q);
    rev.push(0usize);
    let mut weight = q;
    if (p_bits & 1) == 1 {
        weight >>= 1;
        rev.push(weight);
    }
    while weight > 1 {
        weight >>= 2;
        let cur_len = rev.len();
        for d in 1..4 {
            let add_w = d * weight;
            for i in 0..cur_len {
                let v = rev[i] + add_w;
                rev.push(v);
            }
        }
    }

    // Fused digit-reversed post-twiddle + exact energy + top-K_top selection
    let mut total_e = 0.0f64;
    let mut top: Vec<(f64, usize)> = Vec::with_capacity(k_top + 1);
    for i in 0..q {
        let s = rev[i];
        let cr = re[i];
        let ci = im[i];
        let tr = tw_r[s];
        let ti = tw_i[s];
        let x_even = cr * tr - ci * ti;
        let x_odd = -(cr * ti + ci * tr);
        total_e += x_even * x_even + x_odd * x_odd;

        let k1 = s << 1;
        let k2 = m - 1 - k1;
        insert_top(&mut top, k_top, x_even.abs(), k1);
        insert_top(&mut top, k_top, x_odd.abs(), k2);
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{}", total_e.round() as i64).unwrap();
    for (idx, &(_, k)) in top.iter().enumerate() {
        if idx > 0 {
            write!(out, " ").unwrap();
        }
        write!(out, "{}", k).unwrap();
    }
    writeln!(out).unwrap();
}
