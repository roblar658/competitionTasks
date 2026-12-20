use std::io::{self, Read, Write};

fn push_i64(out: &mut Vec<u8>, v: i64) {
    let mut u = if v < 0 {
        out.push(b'-');
        v.unsigned_abs()
    } else {
        v as u64
    };
    if u == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut k = 0usize;
    while u > 0 {
        tmp[k] = b'0' + (u % 10) as u8;
        u /= 10;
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

    let next_i64 = |idx: &mut usize| -> i64 {
        while *idx < len && buf[*idx] <= b' ' {
            *idx += 1;
        }
        let neg = if *idx < len && buf[*idx] == b'-' {
            *idx += 1;
            true
        } else {
            false
        };
        let mut v = 0i64;
        while *idx < len && buf[*idx] > b' ' {
            v = v * 10 + (buf[*idx] - b'0') as i64;
            *idx += 1;
        }
        if neg { -v } else { v }
    };

    let n = next_i64(&mut idx) as usize;
    let k = next_i64(&mut idx) as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(next_i64(&mut idx));
    }

    let mut tmp = vec![0i64; n];
    let mut m = n;
    for _ in 0..k {
        let half = m >> 1;
        for i in 0..half {
            let even = a[2 * i];
            let odd = a[2 * i + 1];
            let d = odd - even;
            tmp[i] = even + (d >> 1);
            tmp[half + i] = d;
        }
        a[..m].copy_from_slice(&tmp[..m]);
        m = half;
    }

    let mut out = Vec::with_capacity(n * 8 + 16);
    for (i, &x) in a.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i64(&mut out, x);
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
