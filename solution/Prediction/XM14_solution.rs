use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(it.next().unwrap().parse::<i64>().unwrap());
    }

    let mut r0 = 0i128;
    let mut r1 = 0i128;
    let mut r2 = 0i128;
    for i in 0..n {
        let xi = x[i] as i128;
        r0 += xi * xi;
        if i + 1 < n {
            r1 += xi * (x[i + 1] as i128);
        }
        if i + 2 < n {
            r2 += xi * (x[i + 2] as i128);
        }
    }

    let det = (r0 * r0 - r1 * r1) as f64;
    let a1 = ((r1 * (r0 - r2)) as f64) / det;
    let a2 = ((r0 * r2 - r1 * r1) as f64) / det;
    let q1 = (1024.0 * a1).round() as i64;
    let q2 = (1024.0 * a2).round() as i64;

    let q1_w = q1 as i128;
    let q2_w = q2 as i128;
    let mut l1 = 0i128;
    for i in 2..n {
        let pred = (q1_w * (x[i - 1] as i128) + q2_w * (x[i - 2] as i128) + 512) >> 10;
        l1 += ((x[i] as i128) - pred).abs();
    }

    let out = format!("{} {} {}\n", q1, q2, l1);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
