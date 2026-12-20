use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn next_i32(&mut self) -> Option<i32> {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= len {
            return None;
        }
        let mut val: i32 = 0;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i32;
            self.pos += 1;
        }
        Some(val)
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let rows = match sc.next_i32() {
        Some(v) => v as usize,
        None => return,
    };
    let cols = sc.next_i32().unwrap() as usize;

    let mut r_nn = vec![0i32; cols + 1];
    let mut r_n = vec![0i32; cols + 1];
    let mut row = vec![0i32; cols + 1];

    let mut total_l1: i64 = 0;
    let mut zero_cnt: i64 = 0;

    for _ in 0..rows {
        for slot in &mut row[..cols] {
            *slot = sc.next_i32().unwrap();
        }
        row[cols] = 0;

        let mut w = 0i32;
        let mut nw = 0i32;
        let mut n = r_n[0];
        let mut d_w_ww = 0i32;
        let mut d_n_nw = n;
        let mut d_n_nn = (n - r_nn[0]).abs();

        for c in 0..cols {
            let cur = row[c];
            let ne = r_n[c + 1];
            let nne = r_nn[c + 1];

            let d_ne_n = (ne - n).abs();
            let d_w_nw = (w - nw).abs();
            let d_ne_nne = (ne - nne).abs();
            let diff = (d_w_ww + d_n_nw + d_ne_n) - (d_w_nw + d_n_nn + d_ne_nne);

            let mut pred = if diff > 80 {
                n
            } else if diff < -80 {
                w
            } else {
                let base = ((w + n) >> 1) + ((ne - nw) >> 2);
                if diff > 32 {
                    (base + n) >> 1
                } else if diff < -32 {
                    (base + w) >> 1
                } else if diff > 8 {
                    (3 * base + n) >> 2
                } else if diff < -8 {
                    (3 * base + w) >> 2
                } else {
                    base
                }
            };

            if pred < 0 {
                pred = 0;
            } else if pred > 255 {
                pred = 255;
            }

            let e = cur - pred;
            if e == 0 {
                zero_cnt += 1;
            } else {
                total_l1 += e.abs() as i64;
            }

            d_w_ww = (cur - w).abs();
            w = cur;
            nw = n;
            n = ne;
            d_n_nw = d_ne_n;
            d_n_nn = d_ne_nne;
        }

        std::mem::swap(&mut r_nn, &mut r_n);
        std::mem::swap(&mut r_n, &mut row);
    }

    println!("{} {}", total_l1, zero_cnt);
}
