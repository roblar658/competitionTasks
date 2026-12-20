use std::io::{self, Read, Write};

fn push_u8(out: &mut Vec<u8>, v: u8) {
    if v >= 100 {
        out.push(b'0' + v / 100);
        out.push(b'0' + (v / 10) % 10);
        out.push(b'0' + v % 10);
    } else if v >= 10 {
        out.push(b'0' + v / 10);
        out.push(b'0' + v % 10);
    } else {
        out.push(b'0' + v);
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut idx = 0usize;
    let len = buf.len();

    let next_i32 = |idx: &mut usize| -> i32 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let mut v = 0i32;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as i32;
            *idx += 1;
        }
        v
    };

    let h = next_i32(&mut idx) as usize;
    let w = next_i32(&mut idx) as usize;

    let mut prev = vec![0i32; w];
    let mut cur = vec![0i32; w];
    let mut out = Vec::with_capacity(h * w * 4 + 32);
    let mut cost: i64 = 0;

    for _ in 0..h {
        let mut a = 0i32;
        let mut ul = 0i32;
        for c in 0..w {
            let x = next_i32(&mut idx);
            cur[c] = x;
            let b = prev[c];
            let da = b - ul;
            let db = a - ul;
            let dc = da + db;
            let pa = da.abs();
            let pb = db.abs();
            let pc = dc.abs();
            let pred = if pa <= pb && pa <= pc {
                a
            } else if pb <= pc {
                b
            } else {
                ul
            };
            let res = ((x - pred) & 255) as u8;
            cost += (res as i64).min(256 - res as i64);
            if c > 0 {
                out.push(b' ');
            }
            push_u8(&mut out, res);
            a = x;
            ul = b;
        }
        out.push(b'\n');
        std::mem::swap(&mut prev, &mut cur);
    }

    out.extend_from_slice(cost.to_string().as_bytes());
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
