use std::io::{self, Read, Write};

fn push_u128(out: &mut Vec<u8>, mut v: u128) {
    if v == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 40];
    let mut k = 0usize;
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
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut idx = 0usize;
    let len = buf.len();

    let next_u32 = |idx: &mut usize| -> u32 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let mut v = 0u32;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as u32;
            *idx += 1;
        }
        v
    };

    let q = next_u32(&mut idx) as usize;
    let t60: u128 = 1u128 << 60;
    let mut out = Vec::with_capacity(q * 24);

    for _ in 0..q {
        let n = next_u32(&mut idx) as usize;
        let mut s60: u128 = 0;
        let mut max_d: u32 = 0;
        for _ in 0..n {
            let l = next_u32(&mut idx);
            if l > max_d {
                max_d = l;
            }
            s60 += 1u128 << (60 - l);
        }
        if s60 > t60 {
            out.extend_from_slice(b"UMULIG\n");
        } else if s60 == t60 {
            out.extend_from_slice(b"KOMPLETT 0\n");
        } else {
            out.extend_from_slice(b"GYLDIG ");
            push_u128(&mut out, (t60 - s60) >> (60 - max_d));
            out.push(b'\n');
        }
    }

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
