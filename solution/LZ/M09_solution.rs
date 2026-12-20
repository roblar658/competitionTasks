use std::io::{self, Read, Write};

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut idx = 0usize;
    let len = buf.len();

    let next_usize = |idx: &mut usize| -> usize {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let mut v = 0usize;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as usize;
            *idx += 1;
        }
        v
    };

    let next_byte = |idx: &mut usize| -> u8 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let b = buf[*idx];
        *idx += 1;
        b
    };

    let t = next_usize(&mut idx);
    let mut out = Vec::with_capacity(200_005);

    for _ in 0..t {
        let offset = next_usize(&mut idx);
        let length = next_usize(&mut idx);
        let ch = next_byte(&mut idx);

        if length > 0 {
            let start = out.len() - offset;
            if length <= offset {
                out.extend_from_within(start..start + length);
            } else {
                let mut rem = length;
                while rem > 0 {
                    let avail = out.len() - start;
                    let take = rem.min(avail);
                    out.extend_from_within(start..start + take);
                    rem -= take;
                }
            }
        }
        if ch != b'-' {
            out.push(ch);
        }
    }

    out.push(b'\n');
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
