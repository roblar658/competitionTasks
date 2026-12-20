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

    let m = next_usize(&mut idx);
    let mut dict: Vec<(usize, usize)> = Vec::with_capacity(m + 128);
    dict.resize(128, (0, 1));

    let mut out = Vec::with_capacity(m * 2 + 16);
    let first = next_usize(&mut idx);
    out.push(first as u8);
    let mut ps = 0usize;
    let mut pl = 1usize;

    for _ in 1..m {
        let code = next_usize(&mut idx);
        let cs = out.len();
        let cl = if code < 128 {
            out.push(code as u8);
            1
        } else if code < dict.len() {
            let (es, el) = dict[code];
            out.extend_from_within(es..es + el);
            el
        } else {
            out.extend_from_within(ps..ps + pl);
            let ch0 = out[ps];
            out.push(ch0);
            pl + 1
        };
        dict.push((ps, pl + 1));
        ps = cs;
        pl = cl;
    }

    out.push(b'\n');
    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
