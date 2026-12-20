use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let Some(n_s) = it.next() else { return };
    let n: usize = n_s.parse().unwrap();
    let l_max: usize = it.next().unwrap().parse().unwrap();
    let mut w: Vec<u64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();
    w.sort_unstable();

    let mut prev = w.clone();
    let mut pkgs = Vec::with_capacity(n);
    let mut cur = Vec::with_capacity(2 * n);

    for _ in 0..l_max - 1 {
        pkgs.clear();
        let mut i = 0;
        while i + 1 < prev.len() {
            pkgs.push(prev[i] + prev[i + 1]);
            i += 2;
        }
        cur.clear();
        let (mut a, mut b) = (0usize, 0usize);
        while a < w.len() && b < pkgs.len() {
            if w[a] <= pkgs[b] {
                cur.push(w[a]);
                a += 1;
            } else {
                cur.push(pkgs[b]);
                b += 1;
            }
        }
        cur.extend_from_slice(&w[a..]);
        cur.extend_from_slice(&pkgs[b..]);
        std::mem::swap(&mut prev, &mut cur);
    }

    let need = 2 * n - 2;
    let ans: u128 = prev[..need].iter().map(|&x| x as u128).sum();
    println!("{}", ans);
}
