use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let t: usize = it.next().unwrap().parse().unwrap();

    // Store dictionary phrases as (start, end) slices directly inside the output buffer!
    let mut spans: Vec<(usize, usize)> = Vec::with_capacity(t + 1);
    spans.push((0, 0));
    let mut out: Vec<u8> = Vec::with_capacity(t * 3 + 16);

    for _ in 0..t {
        let idx: usize = it.next().unwrap().parse().unwrap();
        let ch = it.next().unwrap().as_bytes()[0];
        let (s, e) = spans[idx];
        let start = out.len();
        if s < e {
            out.extend_from_within(s..e);
        }
        if ch != b'-' {
            out.push(ch);
            spans.push((start, out.len()));
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
