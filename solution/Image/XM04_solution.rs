use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let mode = it.next().unwrap();
    let rows: usize = it.next().unwrap().parse().unwrap();
    let cols: usize = it.next().unwrap().parse().unwrap();

    let mut out = String::with_capacity(rows * cols * 15);
    if mode == "FWD" {
        for _ in 0..rows {
            for c in 0..cols {
                let r: i64 = it.next().unwrap().parse().unwrap();
                let g: i64 = it.next().unwrap().parse().unwrap();
                let b: i64 = it.next().unwrap().parse().unwrap();
                let y = (r + (g << 1) + b) >> 2;
                let u = b - g;
                let v = r - g;
                if c > 0 {
                    out.push(' ');
                }
                let _ = write!(out, "{} {} {}", y, u, v);
            }
            out.push('\n');
        }
    } else {
        for _ in 0..rows {
            for c in 0..cols {
                let y: i64 = it.next().unwrap().parse().unwrap();
                let u: i64 = it.next().unwrap().parse().unwrap();
                let v: i64 = it.next().unwrap().parse().unwrap();
                let g = y - ((u + v) >> 2);
                let r = v + g;
                let b = u + g;
                if c > 0 {
                    out.push(' ');
                }
                let _ = write!(out, "{} {} {}", r, g, b);
            }
            out.push('\n');
        }
    }

    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
