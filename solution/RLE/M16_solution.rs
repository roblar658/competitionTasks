use std::io::{self, Read};

fn next_run(s: &[u8], i: &mut usize) -> Option<(u64, u8)> {
    let n = s.len();
    if *i >= n {
        return None;
    }
    let mut cnt = 0u64;
    while *i < n && s[*i].is_ascii_digit() {
        cnt = cnt * 10 + (s[*i] - b'0') as u64;
        *i += 1;
    }
    let ch = s[*i];
    *i += 1;
    Some((cnt, ch))
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let text = std::str::from_utf8(&input).unwrap();
    let mut it = text.split_whitespace();
    let s1 = it.next().unwrap().as_bytes();
    let s2 = it.next().unwrap().as_bytes();

    let mut i = 0usize;
    let mut j = 0usize;
    let mut r1 = next_run(s1, &mut i);
    let mut r2 = next_run(s2, &mut j);
    let mut diff: u128 = 0;

    while let (Some((mut c1, ch1)), Some((mut c2, ch2))) = (r1, r2) {
        if c1 < c2 {
            if ch1 != ch2 {
                diff += c1 as u128;
            }
            c2 -= c1;
            r1 = next_run(s1, &mut i);
            r2 = Some((c2, ch2));
        } else if c2 < c1 {
            if ch1 != ch2 {
                diff += c2 as u128;
            }
            c1 -= c2;
            r1 = Some((c1, ch1));
            r2 = next_run(s2, &mut j);
        } else {
            if ch1 != ch2 {
                diff += c1 as u128;
            }
            r1 = next_run(s1, &mut i);
            r2 = next_run(s2, &mut j);
        }
    }

    println!("{}", diff);
}
