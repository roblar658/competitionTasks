use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let mode = it.next().unwrap();
    let n: usize = it.next().unwrap().parse().unwrap();

    if mode == "ENC" {
        let mut out_body = String::with_capacity(n * 5);
        let mut out_count = 0usize;
        let mut zeros = 0usize;

        let flush_zeros = |z: usize, body: &mut String, cnt: &mut usize| {
            let mut m = z + 1;
            while m > 1 {
                if *cnt > 0 {
                    body.push(' ');
                }
                if (m & 1) == 1 {
                    body.push_str("RUNB");
                } else {
                    body.push_str("RUNA");
                }
                *cnt += 1;
                m >>= 1;
            }
        };

        for _ in 0..n {
            let tok = it.next().unwrap();
            if tok == "0" {
                zeros += 1;
            } else {
                if zeros > 0 {
                    flush_zeros(zeros, &mut out_body, &mut out_count);
                    zeros = 0;
                }
                if out_count > 0 {
                    out_body.push(' ');
                }
                out_body.push_str(tok);
                out_count += 1;
            }
        }
        if zeros > 0 {
            flush_zeros(zeros, &mut out_body, &mut out_count);
        }

        let mut out = String::with_capacity(out_body.len() + 24);
        let _ = writeln!(out, "{}", out_count);
        out.push_str(&out_body);
        out.push('\n');
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
    } else {
        let mut out_body = String::with_capacity(n * 4);
        let mut out_count = 0usize;
        let mut zeros = 0usize;
        let mut weight = 1usize;

        let flush_zeros = |z: usize, body: &mut String, cnt: &mut usize| {
            for _ in 0..z {
                if *cnt > 0 {
                    body.push(' ');
                }
                body.push('0');
                *cnt += 1;
            }
        };

        for _ in 0..n {
            let tok = it.next().unwrap();
            if tok == "RUNA" {
                zeros += weight;
                weight <<= 1;
            } else if tok == "RUNB" {
                zeros += weight << 1;
                weight <<= 1;
            } else {
                if zeros > 0 {
                    flush_zeros(zeros, &mut out_body, &mut out_count);
                    zeros = 0;
                    weight = 1;
                }
                if out_count > 0 {
                    out_body.push(' ');
                }
                out_body.push_str(tok);
                out_count += 1;
            }
        }
        if zeros > 0 {
            flush_zeros(zeros, &mut out_body, &mut out_count);
        }

        let mut out = String::with_capacity(out_body.len() + 24);
        let _ = writeln!(out, "{}", out_count);
        out.push_str(&out_body);
        out.push('\n');
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
    }
}
