use std::io::{self, Read, Write};

fn bitrev<'a>(a: &[&'a [u8]], start: usize, step: usize, len: usize, out: &mut Vec<&'a [u8]>) {
    match len {
        8 => {
            out.push(a[start]);
            out.push(a[start + 4 * step]);
            out.push(a[start + 2 * step]);
            out.push(a[start + 6 * step]);
            out.push(a[start + step]);
            out.push(a[start + 5 * step]);
            out.push(a[start + 3 * step]);
            out.push(a[start + 7 * step]);
        }
        4 => {
            out.push(a[start]);
            out.push(a[start + 2 * step]);
            out.push(a[start + step]);
            out.push(a[start + 3 * step]);
        }
        2 => {
            out.push(a[start]);
            out.push(a[start + step]);
        }
        1 => {
            out.push(a[start]);
        }
        _ => {
            let half = len >> 1;
            let step2 = step << 1;
            bitrev(a, start, step2, half, out);
            bitrev(a, start + step, step2, half, out);
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut it = input.split(|&c| c <= b' ').filter(|s| !s.is_empty());
    let n_tok = it.next().unwrap();
    let mut n = 0usize;
    for &c in n_tok {
        n = n * 10 + (c - b'0') as usize;
    }
    let mut toks: Vec<&[u8]> = Vec::with_capacity(n);
    toks.extend(it);
    let mut perm: Vec<&[u8]> = Vec::with_capacity(n);
    bitrev(&toks, 0, 1, n, &mut perm);

    let mut out = Vec::with_capacity(input.len() + 4);
    for (idx, tok) in perm.iter().enumerate() {
        if idx > 0 {
            out.push(b' ');
        }
        out.extend_from_slice(tok);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
