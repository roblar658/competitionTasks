use std::io::{self, Read, Write};

#[inline]
fn push_usize(out: &mut Vec<u8>, mut x: usize) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
    }
}

#[inline]
fn count_bits(words: &[u64]) -> u32 {
    words.iter().map(|&w| w.count_ones()).sum()
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut lines = buf
        .split(|&b| b == b'\n' || b == b'\r')
        .filter(|s| !s.is_empty());
    let text = match lines.next() {
        Some(t) => t,
        None => return,
    };
    let pat = match lines.next() {
        Some(p) => p,
        None => return,
    };
    let n = text.len();
    let m = pat.len();
    if m > n {
        io::stdout().write_all(b"0\nNONE\n").unwrap();
        return;
    }

    let num_pos = n - m + 1;
    let mut p_counts = [0usize; 26];
    for &ch in pat {
        if ch != b'?' {
            p_counts[(ch - b'a') as usize] += 1;
        }
    }

    let mut used = Vec::with_capacity(26);
    for c in 0..26 {
        if p_counts[c] > 0 {
            used.push(c);
        }
    }
    if used.is_empty() {
        let mut out = Vec::with_capacity(num_pos * 6 + 16);
        push_usize(&mut out, num_pos);
        out.push(b'\n');
        for i in 0..num_pos {
            if i > 0 {
                out.push(b' ');
            }
            push_usize(&mut out, i);
        }
        out.push(b'\n');
        io::stdout().write_all(&out).unwrap();
        return;
    }

    let mut t_counts = [0usize; 26];
    for &ch in text {
        t_counts[(ch - b'a') as usize] += 1;
    }
    for &c in &used {
        if t_counts[c] == 0 {
            io::stdout().write_all(b"0\nNONE\n").unwrap();
            return;
        }
    }

    // Sort used letters by rarest in text first for instant candidate collapse
    used.sort_unstable_by_key(|&c| t_counts[c]);

    let t_words = (n + 63) >> 6;
    let c_words = (num_pos + 63) >> 6;
    let mut cand = vec![!0u64; c_words];
    let tail_bits = num_pos & 63;
    if tail_bits != 0 {
        cand[c_words - 1] = (1u64 << tail_bits) - 1;
    }

    let mut t_mask = vec![0u64; t_words + 1];
    let mut p_rev = vec![0u64; ((m + 63) >> 6) + 1];
    let mut early_verify = false;

    for &c in &used {
        let byte_c = b'a' + (c as u8);
        let t_miss = n - t_counts[c];
        let p_cnt = p_counts[c];

        if t_miss < p_cnt {
            // Sparse mismatches in text: build reversed pattern bitmask for byte_c
            let p_words = (m + 63) >> 6;
            for w in p_rev.iter_mut().take(p_words + 1) {
                *w = 0;
            }
            let mm = m - 1;
            for (j, &ch) in pat.iter().enumerate() {
                if ch == byte_c {
                    let bit = mm - j;
                    p_rev[bit >> 6] |= 1u64 << (bit & 63);
                }
            }
            for (k, &ch) in text.iter().enumerate() {
                if ch != byte_c {
                    if k >= mm {
                        let sh = k - mm;
                        let ws = sh >> 6;
                        let bs = sh & 63;
                        if bs == 0 {
                            let lim = p_words.min(c_words.saturating_sub(ws));
                            for w in 0..lim {
                                cand[ws + w] &= !p_rev[w];
                            }
                        } else {
                            let inv_bs = 64 - bs;
                            let mut prev = 0u64;
                            let lim = (p_words + 1).min(c_words.saturating_sub(ws));
                            for w in 0..lim {
                                let cur = if w < p_words { p_rev[w] } else { 0 };
                                let shifted = (cur << bs) | prev;
                                cand[ws + w] &= !shifted;
                                prev = cur >> inv_bs;
                            }
                        }
                    } else {
                        let sh = mm - k;
                        let ws = sh >> 6;
                        let bs = sh & 63;
                        if ws < p_words {
                            let rem_w = (p_words - ws).min(c_words);
                            if bs == 0 {
                                for w in 0..rem_w {
                                    cand[w] &= !p_rev[w + ws];
                                }
                            } else {
                                let inv_bs = 64 - bs;
                                for w in 0..rem_w {
                                    let lo = p_rev[w + ws] >> bs;
                                    let hi = p_rev[w + ws + 1] << inv_bs;
                                    cand[w] &= !(lo | hi);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            // Build text bitmask for byte_c
            for w in t_mask.iter_mut().take(t_words + 1) {
                *w = 0;
            }
            for (i, &ch) in text.iter().enumerate() {
                if ch == byte_c {
                    t_mask[i >> 6] |= 1u64 << (i & 63);
                }
            }
            let mut steps = 0usize;
            for (j, &ch) in pat.iter().enumerate() {
                if ch == byte_c {
                    let ws = j >> 6;
                    let bs = j & 63;
                    if bs == 0 {
                        for w in 0..c_words {
                            let src = w + ws;
                            cand[w] &= if src < t_words { t_mask[src] } else { 0 };
                        }
                    } else {
                        let inv_bs = 64 - bs;
                        for w in 0..c_words {
                            let src = w + ws;
                            let v = if src < t_words {
                                (t_mask[src] >> bs) | (t_mask[src + 1] << inv_bs)
                            } else {
                                0
                            };
                            cand[w] &= v;
                        }
                    }
                    steps += 1;
                    if (steps & 15) == 0 && count_bits(&cand) <= 64 {
                        early_verify = true;
                        break;
                    }
                }
            }
            if early_verify {
                break;
            }
        }

        let rem_cnt = count_bits(&cand);
        if rem_cnt == 0 {
            io::stdout().write_all(b"0\nNONE\n").unwrap();
            return;
        }
        if rem_cnt <= 64 {
            early_verify = true;
            break;
        }
    }

    // Collect matches (with direct verification if exited early)
    let mut matches = Vec::new();
    for (w, &bits_orig) in cand.iter().enumerate() {
        let mut bits = bits_orig;
        while bits != 0 {
            let tz = bits.trailing_zeros() as usize;
            let pos = (w << 6) + tz;
            bits &= bits - 1;
            if pos >= num_pos {
                break;
            }
            if early_verify {
                let slice = &text[pos..pos + m];
                let mut ok = true;
                for j in 0..m {
                    let pj = pat[j];
                    if pj != b'?' && pj != slice[j] {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
            }
            matches.push(pos);
        }
    }

    if matches.is_empty() {
        io::stdout().write_all(b"0\nNONE\n").unwrap();
    } else {
        let mut out = Vec::with_capacity(matches.len() * 6 + 16);
        push_usize(&mut out, matches.len());
        out.push(b'\n');
        for (i, &pos) in matches.iter().enumerate() {
            if i > 0 {
                out.push(b' ');
            }
            push_usize(&mut out, pos);
        }
        out.push(b'\n');
        io::stdout().write_all(&out).unwrap();
    }
}

