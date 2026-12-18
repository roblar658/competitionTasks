use std::io::{self, Read};

const ALPHA: i128 = -103949;
const BETA: i128 = -3472;
const GAMMA: i128 = 57862;
const DELTA: i128 = 29066;

#[inline]
fn fp(v: i128) -> i128 {
    (v + 32768).div_euclid(65536)
}

fn forward_transform(a: &mut [i128], n: usize, levels: usize) {
    let mut s = Vec::with_capacity(n / 2);
    let mut d = Vec::with_capacity(n / 2);

    for level in 1..=levels {
        let m = n >> (level - 1);
        let half = m >> 1;

        s.clear();
        d.clear();
        for i in 0..half {
            s.push(a[2 * i]);
            d.push(a[2 * i + 1]);
        }

        for i in 0..half {
            d[i] += fp(ALPHA * (s[i] + s[(i + 1).min(half - 1)]));
        }
        for i in 0..half {
            s[i] += fp(BETA * (d[i.saturating_sub(1)] + d[i]));
        }
        for i in 0..half {
            d[i] += fp(GAMMA * (s[i] + s[(i + 1).min(half - 1)]));
        }
        for i in 0..half {
            s[i] += fp(DELTA * (d[i.saturating_sub(1)] + d[i]));
        }

        a[..half].copy_from_slice(&s);
        a[half..m].copy_from_slice(&d);
    }
}

fn inverse_transform(a: &mut [i128], n: usize, levels: usize) {
    let mut s = Vec::with_capacity(n / 2);
    let mut d = Vec::with_capacity(n / 2);

    for level in (1..=levels).rev() {
        let m = n >> (level - 1);
        let half = m >> 1;

        s.clear();
        d.clear();
        s.extend_from_slice(&a[..half]);
        d.extend_from_slice(&a[half..m]);

        for i in 0..half {
            s[i] -= fp(DELTA * (d[i.saturating_sub(1)] + d[i]));
        }
        for i in 0..half {
            d[i] -= fp(GAMMA * (s[i] + s[(i + 1).min(half - 1)]));
        }
        for i in 0..half {
            s[i] -= fp(BETA * (d[i.saturating_sub(1)] + d[i]));
        }
        for i in 0..half {
            d[i] -= fp(ALPHA * (s[i] + s[(i + 1).min(half - 1)]));
        }

        for i in 0..half {
            a[2 * i] = s[i];
            a[2 * i + 1] = d[i];
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let mode = match it.next() {
        Some(m) => m,
        None => return,
    };
    let n: usize = it.next().unwrap().parse().unwrap();
    let levels: usize = it.next().unwrap().parse().unwrap();
    let mut a: Vec<i128> = it.take(n).map(|x| x.parse().unwrap()).collect();

    match mode {
        "FWD" => forward_transform(&mut a, n, levels),
        "INV" => inverse_transform(&mut a, n, levels),
        _ => panic!("Invalid mode: {}", mode),
    }

    let out = a
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("{}", out);
}
