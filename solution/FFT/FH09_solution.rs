use std::f64::consts::PI;
use std::io::{self, Read};

fn build_roots(m: usize, sign: f64) -> (Vec<f64>, Vec<f64>) {
    let mut rr = vec![0.0f64; m];
    let mut ri = vec![0.0f64; m];
    let mut half = 1usize;
    while half < m {
        let ang = sign * PI / (half as f64);
        for k in 0..half {
            let (s, c) = (ang * (k as f64)).sin_cos();
            rr[half + k] = c;
            ri[half + k] = s;
        }
        half <<= 1;
    }
    (rr, ri)
}

fn dif_fft(ar: &mut [f64], ai: &mut [f64], rr: &[f64], ri: &[f64]) {
    let m = ar.len();
    let mut len = m;
    while len >= 2 {
        let half = len >> 1;
        let wr = &rr[half..len];
        let wi = &ri[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u_r = ar[i + k];
                let u_i = ai[i + k];
                let v_r = ar[i + k + half];
                let v_i = ai[i + k + half];
                ar[i + k] = u_r + v_r;
                ai[i + k] = u_i + v_i;
                let dr = u_r - v_r;
                let di = u_i - v_i;
                let cr = wr[k];
                let ci = wi[k];
                ar[i + k + half] = dr * cr - di * ci;
                ai[i + k + half] = dr * ci + di * cr;
            }
            i += len;
        }
        len = half;
    }
}

fn dit_ifft(ar: &mut [f64], ai: &mut [f64], rr: &[f64], ri: &[f64]) {
    let m = ar.len();
    let mut len = 2usize;
    while len <= m {
        let half = len >> 1;
        let wr = &rr[half..len];
        let wi = &ri[half..len];
        let mut i = 0;
        while i < m {
            for k in 0..half {
                let u_r = ar[i + k];
                let u_i = ai[i + k];
                let vr = ar[i + k + half];
                let vi = ai[i + k + half];
                let cr = wr[k];
                let ci = wi[k];
                let tr = vr * cr - vi * ci;
                let ti = vr * ci + vi * cr;
                ar[i + k] = u_r + tr;
                ai[i + k] = u_i + ti;
                ar[i + k + half] = u_r - tr;
                ai[i + k + half] = u_i - ti;
            }
            i += len;
        }
        len <<= 1;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let s = it.next().unwrap().as_bytes();
    let t = it.next().unwrap().as_bytes();

    if s == t {
        println!("{} 0", n);
        return;
    }
    if n <= 32 {
        let mut best_m = 0usize;
        let mut best_d = 0usize;
        for d in 0..n {
            let mut cnt = 0usize;
            for i in 0..n {
                if s[i] == t[(i + d) % n] {
                    cnt += 1;
                }
            }
            if cnt > best_m {
                best_m = cnt;
                best_d = d;
            }
        }
        println!("{} {}", best_m, best_d);
        return;
    }

    let is_pow2 = n.is_power_of_two();
    let m = if is_pow2 { n } else { (2 * n - 1).next_power_of_two() };

    // 2-pair complex encoding: (A, C) in pair 1, (G, T) in pair 2
    // Re((a_s + i*c_s)*(a_t - i*c_t)) = a_s*a_t + c_s*c_t
    let mut p1r = vec![0.0f64; m];
    let mut p1i = vec![0.0f64; m];
    let mut p2r = vec![0.0f64; m];
    let mut p2i = vec![0.0f64; m];
    for i in 0..n {
        match s[n - 1 - i] {
            b'A' => p1r[i] = 1.0,
            b'C' => p1i[i] = 1.0,
            b'G' => p2r[i] = 1.0,
            _ => p2i[i] = 1.0,
        }
    }

    let t_len = if is_pow2 { n } else { 2 * n - 1 };
    let mut q1r = vec![0.0f64; m];
    let mut q1i = vec![0.0f64; m];
    let mut q2r = vec![0.0f64; m];
    let mut q2i = vec![0.0f64; m];
    for j in 0..t_len {
        let ch = if j < n { t[j] } else { t[j - n] };
        match ch {
            b'A' => q1r[j] = 1.0,
            b'C' => q1i[j] = -1.0,
            b'G' => q2r[j] = 1.0,
            _ => q2i[j] = -1.0,
        }
    }

    let (fr, fi) = build_roots(m, -1.0);
    let (ir, ii) = build_roots(m, 1.0);

    dif_fft(&mut p1r, &mut p1i, &fr, &fi);
    dif_fft(&mut q1r, &mut q1i, &fr, &fi);
    dif_fft(&mut p2r, &mut p2i, &fr, &fi);
    dif_fft(&mut q2r, &mut q2i, &fr, &fi);

    for k in 0..m {
        let r1 = p1r[k] * q1r[k] - p1i[k] * q1i[k];
        let i1 = p1r[k] * q1i[k] + p1i[k] * q1r[k];
        let r2 = p2r[k] * q2r[k] - p2i[k] * q2i[k];
        let i2 = p2r[k] * q2i[k] + p2i[k] * q2r[k];
        p1r[k] = r1 + r2;
        p1i[k] = i1 + i2;
    }

    dit_ifft(&mut p1r, &mut p1i, &ir, &ii);

    let inv_m = 1.0 / (m as f64);
    let mut best_m = 0usize;
    let mut best_d = 0usize;
    if is_pow2 {
        let mask = n - 1;
        for d in 0..n {
            let idx = (n - 1 + d) & mask;
            let matches = (p1r[idx] * inv_m).round() as usize;
            if matches > best_m {
                best_m = matches;
                best_d = d;
            }
        }
    } else {
        for d in 0..n {
            let matches = (p1r[n - 1 + d] * inv_m).round() as usize;
            if matches > best_m {
                best_m = matches;
                best_d = d;
            }
        }
    }

    println!("{} {}", best_m, best_d);
}
