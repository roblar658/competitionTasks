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
    let text = std::str::from_utf8(&input).unwrap();
    let mut it = text.split_whitespace();
    let w: usize = it.next().unwrap().parse().unwrap();
    let l: usize = it.next().unwrap().parse().unwrap();
    let s = it.next().unwrap().as_bytes();
    let n = s.len();

    let mut last1 = [-1i32; 26];
    let mut last2 = [-1i32; 676];
    let mut head3 = vec![-1i32; 17576];
    let mut prev3 = vec![-1i32; n];

    let mut tokens: Vec<(usize, usize, u8)> = Vec::with_capacity(n);
    let mut pos = 0usize;
    let mut indexed = 0usize;

    while pos < n {
        while indexed < pos {
            let c0 = (s[indexed] - b'A') as usize;
            last1[c0] = indexed as i32;
            if indexed + 1 < n {
                let h2 = c0 * 26 + (s[indexed + 1] - b'A') as usize;
                last2[h2] = indexed as i32;
                if indexed + 2 < n {
                    let h3 = h2 * 26 + (s[indexed + 2] - b'A') as usize;
                    prev3[indexed] = head3[h3];
                    head3[h3] = indexed as i32;
                }
            }
            indexed += 1;
        }

        let win_start = pos.saturating_sub(w) as i32;
        let max_len = l.min(n - pos);
        let mut best_len = 0usize;
        let mut best_start = 0usize;

        if max_len >= 3 {
            let h3 = (((s[pos] - b'A') as usize) * 26 + (s[pos + 1] - b'A') as usize) * 26
                + (s[pos + 2] - b'A') as usize;
            let mut st = head3[h3];
            while st >= win_start {
                let u = st as usize;
                if best_len < 3 || s[u + best_len] == s[pos + best_len] {
                    if best_len < 3 || s[u + 3..u + best_len] == s[pos + 3..pos + best_len] {
                        let mut mlen = best_len.max(3);
                        while mlen < max_len && s[u + mlen] == s[pos + mlen] {
                            mlen += 1;
                        }
                        if mlen > best_len {
                            best_len = mlen;
                            best_start = u;
                            if best_len == max_len {
                                break;
                            }
                        }
                    }
                }
                st = prev3[u];
            }
        }

        if best_len == 0 && max_len >= 2 {
            let h2 = ((s[pos] - b'A') as usize) * 26 + (s[pos + 1] - b'A') as usize;
            let st = last2[h2];
            if st >= win_start {
                best_len = 2;
                best_start = st as usize;
            }
        }

        if best_len == 0 {
            let st = last1[(s[pos] - b'A') as usize];
            if st >= win_start {
                best_len = 1;
                best_start = st as usize;
            }
        }

        if best_len == 0 {
            tokens.push((0, 0, s[pos]));
            pos += 1;
        } else if pos + best_len < n {
            tokens.push((pos - best_start, best_len, s[pos + best_len]));
            pos += best_len + 1;
        } else {
            tokens.push((pos - best_start, best_len, b'-'));
            pos += best_len;
        }
    }

    let mut out = Vec::with_capacity(tokens.len() * 12 + 16);
    push_usize(&mut out, tokens.len());
    out.push(b'\n');
    for (off, len, ch) in tokens {
        push_usize(&mut out, off);
        out.push(b' ');
        push_usize(&mut out, len);
        out.push(b' ');
        out.push(ch);
        out.push(b'\n');
    }

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
