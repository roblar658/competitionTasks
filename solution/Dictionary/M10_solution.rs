use std::io::{self, Read, Write};

fn push_usize(out: &mut Vec<u8>, mut v: usize) {
    let mut tmp = [0u8; 20];
    let mut k = 0usize;
    if v == 0 {
        out.push(b'0');
        return;
    }
    while v > 0 {
        tmp[k] = b'0' + (v % 10) as u8;
        v /= 10;
        k += 1;
    }
    while k > 0 {
        k -= 1;
        out.push(tmp[k]);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let s = std::str::from_utf8(&input).unwrap().trim().as_bytes();

    let mut trie: Vec<[u32; 26]> = Vec::with_capacity(s.len() / 2 + 16);
    trie.push([0u32; 26]);
    let mut tokens: Vec<(usize, u8)> = Vec::with_capacity(s.len() / 2 + 16);
    let mut curr = 0usize;

    for &b in s {
        let c = (b - b'A') as usize;
        let nxt = trie[curr][c];
        if nxt != 0 {
            curr = nxt as usize;
        } else {
            tokens.push((curr, b));
            let new_id = trie.len() as u32;
            trie[curr][c] = new_id;
            trie.push([0u32; 26]);
            curr = 0;
        }
    }
    if curr != 0 {
        tokens.push((curr, b'-'));
    }

    let mut out = Vec::with_capacity(tokens.len() * 9 + 16);
    push_usize(&mut out, tokens.len());
    out.push(b'\n');
    for (id, ch) in tokens {
        push_usize(&mut out, id);
        out.push(b' ');
        out.push(ch);
        out.push(b'\n');
    }

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
