use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let levels: usize = it.next().unwrap().parse().unwrap();
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(it.next().unwrap().parse::<i64>().unwrap() as f64);
    }

    let s7 = 7.0_f64.sqrt();
    let denom = 16.0 * 2.0_f64.sqrt();
    let h0 = (1.0 - s7) / denom;
    let h1 = (5.0 + s7) / denom;
    let h2 = (14.0 + 2.0 * s7) / denom;
    let h3 = (14.0 - 2.0 * s7) / denom;
    // h4 == h0
    let h5 = (-3.0 + s7) / denom;
    // g = [h5, -h0, h3, -h2, h1, -h0]
    let g0 = h5;
    let g1 = -h0;
    let g2 = h3;
    let g3 = -h2;
    let g4 = h1;

    let mut detail_energies = Vec::with_capacity(levels);
    let mut ext = Vec::with_capacity(n + 4);
    for _ in 0..levels {
        let m = a.len();
        let half = m >> 1;
        ext.clear();
        ext.extend_from_slice(&a);
        if m >= 4 {
            ext.extend_from_slice(&a[..4]);
        } else {
            // m == 2: wrap twice so length == 6 == m + 4
            ext.extend_from_slice(&a);
            ext.extend_from_slice(&a);
        }

        let mut next_a = Vec::with_capacity(half);
        let mut ed = 0.0f64;
        for i in 0..half {
            let p = i << 1;
            let v0 = ext[p];
            let v1 = ext[p + 1];
            let v2 = ext[p + 2];
            let v3 = ext[p + 3];
            let v4 = ext[p + 4];
            let v5 = ext[p + 5];
            next_a.push(h0 * (v0 + v4) + h1 * v1 + h2 * v2 + h3 * v3 + h5 * v5);
            let dv = g0 * v0 + g1 * (v1 + v5) + g2 * v2 + g3 * v3 + g4 * v4;
            ed += dv * dv;
        }
        detail_energies.push(ed);
        a = next_a;
    }

    let ea: f64 = a.iter().map(|&v| v * v).sum();
    let mut out = String::with_capacity((levels + 1) * 16);
    let _ = write!(out, "{}", ea.round() as i64);
    for &ed in detail_energies.iter().rev() {
        let _ = write!(out, " {}", ed.round() as i64);
    }
    out.push('\n');
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
