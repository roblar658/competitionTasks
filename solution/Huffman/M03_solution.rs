use std::io::{self, Read, Write};

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let s = std::str::from_utf8(&input).unwrap();
    let mut it = s.split_whitespace();
    let k: usize = it.next().unwrap().parse().unwrap();

    let mut trie: Vec<[i32; 2]> = vec![[0, 0]];
    for _ in 0..k {
        let sym = it.next().unwrap().as_bytes()[0] as i32;
        let code = it.next().unwrap().as_bytes();
        let mut u = 0usize;
        let last = code.len() - 1;
        for (j, &b) in code.iter().enumerate() {
            let bit = (b - b'0') as usize;
            if j == last {
                trie[u][bit] = -sym;
            } else {
                if trie[u][bit] == 0 {
                    let nxt = trie.len() as i32;
                    trie[u][bit] = nxt;
                    trie.push([0, 0]);
                }
                u = trie[u][bit] as usize;
            }
        }
    }

    let bits = it.next().unwrap().as_bytes();
    let mut out = Vec::with_capacity(bits.len() + 1);
    let mut u = 0usize;
    for &b in bits {
        let nxt = trie[u][(b - b'0') as usize];
        if nxt < 0 {
            out.push((-nxt) as u8);
            u = 0;
        } else {
            u = nxt as usize;
        }
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
