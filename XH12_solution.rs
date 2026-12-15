use std::fmt::Write;
use std::io::{self, Read, Write as IoWrite};

#[inline(always)]
fn next_i64(buf: &[u8], idx: &mut usize) -> Option<i64> {
    let len = buf.len();
    while *idx < len && buf[*idx] <= b' ' {
        *idx += 1;
    }
    if *idx >= len {
        return None;
    }

    let mut neg = false;
    match buf[*idx] {
        b'-' => {
            neg = true;
            *idx += 1;
        }
        b'+' => {
            *idx += 1;
        }
        _ => {}
    }

    let mut val: i64 = 0;
    while *idx < len && buf[*idx] > b' ' {
        val = val * 10 + (buf[*idx] - b'0') as i64;
        *idx += 1;
    }

    Some(if neg { -val } else { val })
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();

    let mut idx = 0;
    let n = match next_i64(&buf, &mut idx) {
        Some(v) => v as usize,
        None => return,
    };
    let p = next_i64(&buf, &mut idx).unwrap() as usize;

    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(next_i64(&buf, &mut idx).unwrap() as i32);
    }

    // 1. Eksakt (biased) autokorrelasjon r_0 .. r_P
    let mut r = [0_i64; 9];
    for k in 0..=p {
        r[k] = x[..n - k]
            .iter()
            .zip(&x[k..])
            .map(|(&a, &b)| (a as i64) * (b as i64))
            .sum();
    }

    // 2. In-place Levinson-Durbin-rekursjon på stacken
    let mut a = [0.0_f64; 9];
    let mut e = r[0] as f64;

    for m in 1..=p {
        let mut acc = 0.0;
        for j in 1..m {
            acc += a[j] * (r[m - j] as f64);
        }
        let k_m = (r[m] as f64 - acc) / e;

        let half = (m - 1) >> 1;
        for j in 1..=half {
            let mj = m - j;
            let aj = a[j];
            let amj = a[mj];
            a[j] = aj - k_m * amj;
            a[mj] = amj - k_m * aj;
        }
        if (m & 1) == 0 {
            a[m >> 1] *= 1.0 - k_m;
        }
        a[m] = k_m;
        e *= 1.0 - k_m * k_m;
    }

    // 3. Prediksjonsgevinst (0.01 dB) og Q10-kvantiserte koeffisienter
    let gain_x100 = (1000.0 * ((r[0] as f64) / e).log10()).round() as i64;

    let mut out = String::with_capacity(128);
    writeln!(out, "{gain_x100}").unwrap();
    for k in 1..=p {
        if k > 1 {
            out.push(' ');
        }
        let q_k = (1024.0 * a[k]).round() as i64;
        write!(out, "{q_k}").unwrap();
    }
    out.push('\n');

    io::stdout().write_all(out.as_bytes()).unwrap();
}
