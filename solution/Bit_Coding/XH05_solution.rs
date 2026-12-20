use std::fmt::Write as _;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let q: usize = it.next().unwrap().parse().unwrap();

    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(it.next().unwrap().parse::<u64>().unwrap());
    }

    let u_max = a[n - 1];
    let q_div = u_max / (n as u64);
    let l: u32 = if q_div == 0 { 0 } else { q_div.ilog2() };
    let total_bits: u64 = (n as u64) * (l as u64) + (n as u64) + (u_max >> l) + 1;

    let mut out = String::with_capacity(q * 12 + 32);
    let _ = writeln!(out, "{} {}", l, total_bits);

    for _ in 0..q {
        let cmd = it.next().unwrap();
        let arg: u64 = it.next().unwrap().parse().unwrap();
        if cmd.as_bytes()[0] == b'A' {
            let _ = writeln!(out, "{}", a[arg as usize]);
        } else if arg > u_max {
            out.push_str("-1\n");
        } else {
            let pos = a.partition_point(|&x| x < arg);
            let _ = writeln!(out, "{}", a[pos]);
        }
    }

    io::stdout().write_all(out.as_bytes()).unwrap();
}
