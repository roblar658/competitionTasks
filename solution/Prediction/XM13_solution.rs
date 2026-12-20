use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();

    let x0: i128 = it.next().unwrap().parse().unwrap();
    let x1: i128 = it.next().unwrap().parse().unwrap();
    let x2: i128 = it.next().unwrap().parse().unwrap();
    let x3: i128 = it.next().unwrap().parse().unwrap();

    let mut p1 = x3 - x2;
    let mut p2 = p1 - (x2 - x1);
    let mut p3 = p2 - ((x2 - x1) - (x1 - x0));
    let mut prev = x3;

    let mut e = [0i128; 5];
    for _ in 4..n {
        let v: i128 = it.next().unwrap().parse().unwrap();
        let d1 = v - prev;
        let d2 = d1 - p1;
        let d3 = d2 - p2;
        let d4 = d3 - p3;
        e[0] += v.abs();
        e[1] += d1.abs();
        e[2] += d2.abs();
        e[3] += d3.abs();
        e[4] += d4.abs();
        prev = v;
        p1 = d1;
        p2 = d2;
        p3 = d3;
    }

    let mut best_p = 0usize;
    for p in 1..5 {
        if e[p] < e[best_p] {
            best_p = p;
        }
    }

    let out = format!(
        "{} {}\n{} {} {} {} {}\n",
        best_p, e[best_p], e[0], e[1], e[2], e[3], e[4]
    );
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
