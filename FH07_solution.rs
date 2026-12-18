use std::io::{self, Read, Write};

#[inline(always)]
fn next_i64(bytes: &[u8], pos: &mut usize) -> Option<i64> {
    let len = bytes.len();
    while *pos < len && bytes[*pos] <= b' ' {
        *pos += 1;
    }
    if *pos >= len {
        return None;
    }
    let mut neg = false;
    if bytes[*pos] == b'-' {
        neg = true;
        *pos += 1;
    } else if bytes[*pos] == b'+' {
        *pos += 1;
    }
    let mut val = 0i64;
    while *pos < len {
        let b = bytes[*pos];
        if b < b'0' || b > b'9' {
            break;
        }
        val = val * 10 + (b - b'0') as i64;
        *pos += 1;
    }
    Some(if neg { -val } else { val })
}

#[inline(always)]
fn push_i64(out: &mut Vec<u8>, mut x: i64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    if x < 0 {
        out.push(b'-');
        x = -x;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
    }
}

fn fft<const INVERT: bool>(re: &mut [f64], im: &mut [f64], w_re: &[f64], w_im: &[f64]) {
    let n = re.len();
    let shift = usize::BITS - n.trailing_zeros();

    for i in 1..n {
        let j = i.reverse_bits() >> shift;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    // length = 2 (twiddle = 1)
    let mut i = 0;
    while i < n {
        let ur = re[i];
        let ui = im[i];
        let vr = re[i + 1];
        let vi = im[i + 1];
        re[i] = ur + vr;
        im[i] = ui + vi;
        re[i + 1] = ur - vr;
        im[i + 1] = ui - vi;
        i += 2;
    }

    if n < 4 {
        return;
    }

    // length = 4 (twiddles = 1 og ±i)
    let mut i = 0;
    while i < n {
        let u0r = re[i];
        let u0i = im[i];
        let v0r = re[i + 2];
        let v0i = im[i + 2];
        re[i] = u0r + v0r;
        im[i] = u0i + v0i;
        re[i + 2] = u0r - v0r;
        im[i + 2] = u0i - v0i;

        let u1r = re[i + 1];
        let u1i = im[i + 1];
        let x1r = re[i + 3];
        let x1i = im[i + 3];
        let (v1r, v1i) = if INVERT { (-x1i, x1r) } else { (x1i, -x1r) };
        re[i + 1] = u1r + v1r;
        im[i + 1] = u1i + v1i;
        re[i + 3] = u1r - v1r;
        im[i + 3] = u1i - v1i;
        i += 4;
    }

    // length >= 8
    let w_total = w_re.len() << 1;
    let mut length = 8;
    while length <= n {
        let half = length >> 1;
        let step = w_total / length;
        let mut i = 0;
        while i < n {
            // k = 0 (twiddle = 1)
            let ur = re[i];
            let ui = im[i];
            let vr = re[i + half];
            let vi = im[i + half];
            re[i] = ur + vr;
            im[i] = ui + vi;
            re[i + half] = ur - vr;
            im[i + half] = ui - vi;

            let mut idx = step;
            for k in 1..half {
                let wr = w_re[idx];
                let wi = w_im[idx];
                let xr = re[i + k + half];
                let xi = im[i + k + half];
                let (vr, vi) = if INVERT {
                    (xr * wr + xi * wi, xi * wr - xr * wi)
                } else {
                    (xr * wr - xi * wi, xr * wi + xi * wr)
                };
                let ur = re[i + k];
                let ui = im[i + k];
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + half] = ur - vr;
                im[i + k + half] = ui - vi;
                idx += step;
            }
            i += length;
        }
        length <<= 1;
    }
}

#[inline(always)]
fn unpack_pair(
    ur: f64,
    ui: f64,
    vr: f64,
    vi: f64,
    wr: f64,
    wi: f64,
) -> (f64, f64, f64, f64) {
    let sr = ur + vr;
    let si = ui - vi;
    let dr = ur - vr;
    let di = ui + vi;
    let pr = dr * wi + di * wr;
    let pi = di * wi - dr * wr;
    (sr + pr, si + pi, sr - pr, -si + pi)
}

#[inline(always)]
fn div_c(ar: f64, ai: f64, br: f64, bi: f64) -> (f64, f64) {
    let inv_d = 1.0 / (br * br + bi * bi);
    ((ar * br + ai * bi) * inv_d, (ai * br - ar * bi) * inv_d)
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut pos = 0;

    let Some(n_raw) = next_i64(&input, &mut pos) else {
        return;
    };
    let n = n_raw as usize;
    let m = n >> 1;
    let q = n >> 2;

    // Kvartbølge-rotasjonsfaktorer e^(-2*pi*i*k/N) for k = 0..N/2-1
    let mut w_re = vec![0.0f64; m];
    let mut w_im = vec![0.0f64; m];
    let ang_step = -2.0 * std::f64::consts::PI / (n as f64);
    for k in 0..q {
        let (s, c) = (ang_step * (k as f64)).sin_cos();
        w_re[k] = c;
        w_im[k] = s;
        w_re[k + q] = s;
        w_im[k + q] = -c;
    }

    // Les y og h direkte inn som partalls-/oddetallspar av lengde N/2
    let mut yr = vec![0.0f64; m];
    let mut yi = vec![0.0f64; m];
    for k in 0..m {
        yr[k] = next_i64(&input, &mut pos).unwrap() as f64;
        yi[k] = next_i64(&input, &mut pos).unwrap() as f64;
    }

    let mut hr = vec![0.0f64; m];
    let mut hi = vec![0.0f64; m];
    for k in 0..m {
        hr[k] = next_i64(&input, &mut pos).unwrap() as f64;
        hi[k] = next_i64(&input, &mut pos).unwrap() as f64;
    }

    // 1. To separate komplekse FFT-er av lengde N/2
    fft::<false>(&mut yr, &mut yi, &w_re, &w_im);
    fft::<false>(&mut hr, &mut hi, &w_re, &w_im);

    // 2. Pakk ut Y og H, beregn X = Y / H og pakk direkte til IFFT av lengde N/2
    let x0 = (yr[0] + yi[0]) / (hr[0] + hi[0]);
    let xm = (yr[0] - yi[0]) / (hr[0] - hi[0]);
    yr[0] = x0 + xm;
    yi[0] = x0 - xm;

    let (xqr, xqi) = div_c(yr[q], -yi[q], hr[q], -hi[q]);
    yr[q] = 2.0 * xqr;
    yi[q] = -2.0 * xqi;

    for k in 1..q {
        let mk = m - k;
        let wr = w_re[k];
        let wi = w_im[k];

        let (ykr, yki, ymr, ymi) = unpack_pair(yr[k], yi[k], yr[mk], yi[mk], wr, wi);
        let (hkr, hki, hmr, hmi) = unpack_pair(hr[k], hi[k], hr[mk], hi[mk], wr, wi);

        let (ar, ai) = div_c(ykr, yki, hkr, hki);
        let (cr, ci) = div_c(ymr, ymi, hmr, hmi);

        let sr = ar + cr;
        let si = ai - ci;
        let dr = ar - cr;
        let di = ai + ci;
        let pr = dr * wi - di * wr;
        let pi = dr * wr + di * wi;

        yr[k] = sr + pr;
        yi[k] = si + pi;
        yr[mk] = sr - pr;
        yi[mk] = -si + pi;
    }

    // 3. Invers FFT av lengde N/2 og utskaling med 1/N
    fft::<true>(&mut yr, &mut yi, &w_re, &w_im);

    let mut out = Vec::with_capacity(n * 6);
    let inv_n = 1.0 / (n as f64);
    for k in 0..m {
        if k > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, (yr[k] * inv_n).round() as i64);
        out.push(b' ');
        push_i64(&mut out, (yi[k] * inv_n).round() as i64);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}
