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

fn flush_lits(data: &[u8], mut p: usize, end: usize, encoded: &mut Vec<u8>) {
    while end - p >= 128 {
        encoded.push(127);
        encoded.extend_from_slice(&data[p..p + 128]);
        p += 128;
    }
    if p < end {
        encoded.push((end - p - 1) as u8);
        encoded.extend_from_slice(&data[p..end]);
    }
}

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

    let n = next_usize(&mut idx);
    let mut data = Vec::with_capacity(n);
    for _ in 0..n {
        data.push(next_usize(&mut idx) as u8);
    }

    let mut encoded = Vec::with_capacity(n + n / 64 + 16);
    let mut lit_start = 0usize;
    let mut i = 0usize;
    while i + 2 < n {
        let v = data[i];
        if data[i + 1] == v && data[i + 2] == v {
            if lit_start < i {
                flush_lits(&data, lit_start, i, &mut encoded);
            }
            let mut j = i + 3;
            while j < n && data[j] == v {
                j += 1;
            }
            let mut rem = j - i;
            while rem >= 128 {
                encoded.push(129);
                encoded.push(v);
                rem -= 128;
            }
            if rem >= 3 {
                encoded.push((257 - rem) as u8);
                encoded.push(v);
                rem = 0;
            }
            lit_start = j - rem;
            i = j;
        } else {
            i += 1;
        }
    }
    if lit_start < n {
        flush_lits(&data, lit_start, n, &mut encoded);
    }

    let mut out = Vec::with_capacity(encoded.len() * 4 + 24);
    out.extend_from_slice(encoded.len().to_string().as_bytes());
    out.push(b'\n');
    for (k, &b) in encoded.iter().enumerate() {
        if k > 0 {
            out.push(b' ');
        }
        push_u8(&mut out, b);
    }
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
