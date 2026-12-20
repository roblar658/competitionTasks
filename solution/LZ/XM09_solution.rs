use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let b_len: usize = it.next().unwrap().parse().unwrap();
    let mut block = Vec::with_capacity(b_len);
    for _ in 0..b_len {
        block.push(it.next().unwrap().parse::<u8>().unwrap());
    }

    let mut out: Vec<u8> = Vec::with_capacity(b_len * 2);
    let mut pos = 0usize;

    while pos < b_len {
        let tok = block[pos];
        pos += 1;
        let mut lit_len = (tok >> 4) as usize;
        let match_base = (tok & 0x0F) as usize;

        if lit_len == 15 {
            loop {
                let ext = block[pos];
                pos += 1;
                lit_len += ext as usize;
                if ext < 255 {
                    break;
                }
            }
        }

        if lit_len > 0 {
            out.extend_from_slice(&block[pos..pos + lit_len]);
            pos += lit_len;
        }

        if pos == b_len {
            break;
        }

        let offset = (block[pos] as usize) | ((block[pos + 1] as usize) << 8);
        pos += 2;

        let mut match_len = match_base + 4;
        if match_base == 15 {
            loop {
                let ext = block[pos];
                pos += 1;
                match_len += ext as usize;
                if ext < 255 {
                    break;
                }
            }
        }

        if offset == 1 {
            let v = *out.last().unwrap();
            out.resize(out.len() + match_len, v);
        } else if offset >= match_len {
            let start = out.len() - offset;
            out.extend_from_within(start..start + match_len);
        } else {
            let mut rem = match_len;
            let mut cur_off = offset;
            while rem > cur_off {
                let start = out.len() - cur_off;
                out.extend_from_within(start..out.len());
                rem -= cur_off;
                cur_off <<= 1;
            }
            if rem > 0 {
                let start = out.len() - cur_off;
                out.extend_from_within(start..start + rem);
            }
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
