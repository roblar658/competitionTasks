use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn next_i64(&mut self) -> Option<i64> {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= len {
            return None;
        }
        let mut neg = false;
        if self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        } else if self.buf[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(if neg { -val } else { val })
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let n = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };
    let p = sc.next_i64().unwrap() as usize;
    let mut x = Vec::with_capacity(n);
    for _ in 0..n {
        x.push(sc.next_i64().unwrap());
    }

    let mut r = vec![0.0f64; p + 1];
    for k in 0..=p {
        let mut s: i64 = 0;
        for (&xi, &yi) in x[..n - k].iter().zip(x[k..].iter()) {
            s += xi * yi;
        }
        r[k] = s as f64;
    }

    let mut a = vec![0.0f64; p + 1];
    let mut e = r[0];
    for m in 1..=p {
        let mut acc = 0.0f64;
        for j in 1..m {
            acc += a[j] * r[m - j];
        }
        let km = (r[m] - acc) / e;
        for j in 1..=((m - 1) >> 1) {
            let mj = m - j;
            let aj = a[j];
            let amj = a[mj];
            a[j] = aj - km * amj;
            a[mj] = amj - km * aj;
        }
        if (m & 1) == 0 {
            a[m >> 1] *= 1.0 - km;
        }
        a[m] = km;
        e *= 1.0 - km * km;
    }

    let gain_x100 = (1000.0 * (r[0] / e).log10()).round() as i64;

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(out, "{}", gain_x100).unwrap();
    for k in 1..=p {
        if k > 1 {
            out.write_all(b" ").unwrap();
        }
        let qk = (1024.0 * a[k]).round() as i64;
        write!(out, "{}", qk).unwrap();
    }
    out.write_all(b"\n").unwrap();
}
