use std::io::{self, BufWriter, Read, Write};

fn inverse_1d_legall_53(vec: &[i64]) -> Vec<i64> {
    let m = vec.len();
    let m_s = (m + 1) / 2;
    let m_d = m / 2;

    let mut s = vec[..m_s].to_vec();
    let mut d = vec[m_s..].to_vec();

    // 1. Fortryd update-trinnet
    for i in 0..m_s {
        let d_left = d[i.saturating_sub(1)];
        let d_right = d[i.min(m_d - 1)];
        s[i] -= (d_left + d_right + 2).div_euclid(4);
    }

    // 2. Fortryd predict-trinnet
    for i in 0..m_d {
        d[i] += (s[i] + s[(i + 1).min(m_s - 1)]).div_euclid(2);
    }

    // 3. Flet (interleave) tilbage til én vektor
    let mut a = vec![0; m];
    for i in 0..m_s {
        a[2 * i] = s[i];
    }
    for i in 0..m_d {
        a[2 * i + 1] = d[i];
    }

    a
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let r_tot: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let c_tot: usize = it.next().unwrap().parse().unwrap();
    let levels: usize = it.next().unwrap().parse().unwrap();

    let mut mat = vec![vec![0i64; c_tot]; r_tot];
    for row in mat.iter_mut() {
        for val in row.iter_mut() {
            *val = it.next().unwrap().parse().unwrap();
        }
    }

    // Forudberegn aktive dimensioner (r_l, c_l) for l = 0..L-1
    let mut dims = Vec::with_capacity(levels);
    dims.push((r_tot, c_tot));
    for _ in 0..levels - 1 {
        let &(r_prev, c_prev) = dims.last().unwrap();
        dims.push(((r_prev + 1) / 2, (c_prev + 1) / 2));
    }

    // Iterér baglæns fra l = L - 1 ned til 0
    for &(r, c) in dims.iter().rev() {
        // 1. Kolonner (rækker 0..r-1)
        if r >= 2 {
            let mut col = vec![0i64; r];
            for j in 0..c {
                for i in 0..r {
                    col[i] = mat[i][j];
                }
                let reconstructed = inverse_1d_legall_53(&col);
                for i in 0..r {
                    mat[i][j] = reconstructed[i];
                }
            }
        }

        // 2. Rækker (kolonner 0..c-1)
        if c >= 2 {
            for row in mat.iter_mut().take(r) {
                let reconstructed = inverse_1d_legall_53(&row[..c]);
                row[..c].copy_from_slice(&reconstructed);
            }
        }
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for row in &mat {
        for (j, val) in row.iter().enumerate() {
            if j > 0 {
                write!(out, " ").unwrap();
            }
            write!(out, "{}", val).unwrap();
        }
        writeln!(out).unwrap();
    }
}
