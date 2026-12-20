use std::io::{self, Read, Write};

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let text = std::str::from_utf8(&input).unwrap();
    let mut it = text.split_whitespace();
    let l = it.next().unwrap().as_bytes();
    let primary: usize = it.next().unwrap().parse().unwrap();
    let n = l.len();

    let mut counts = [0usize; 26];
    for &b in l {
        counts[(b - b'A') as usize] += 1;
    }

    let mut pos = [0usize; 26];
    let mut sum = 0usize;
    for c in 0..26 {
        pos[c] = sum;
        sum += counts[c];
    }

    let mut fl = vec![0u32; n];
    for (i, &b) in l.iter().enumerate() {
        let c = (b - b'A') as usize;
        fl[pos[c]] = i as u32;
        pos[c] += 1;
    }

    let mut out = Vec::with_capacity(n + 1);
    let mut row = primary;
    for _ in 0..n {
        row = fl[row] as usize;
        out.push(l[row]);
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
