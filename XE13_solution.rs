use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline(always)]
    fn next_u32(&mut self) -> Option<u32> {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut x = 0u32;
        while self.pos < self.buf.len() {
            let b = self.buf[self.pos];
            if b <= b' ' {
                break;
            }
            x = x * 10 + (b - b'0') as u32;
            self.pos += 1;
        }
        Some(x)
    }
}

fn main() {
    let mut input = Vec::with_capacity(200_000);
    io::stdin().lock().read_to_end(&mut input).unwrap();
    let mut sc = Scanner { buf: &input, pos: 0 };

    let n = match sc.next_u32() {
        Some(v) => v,
        None => return,
    };
    let b1 = sc.next_u32().unwrap() - 1;
    let p = sc.next_u32().unwrap();

    let mut dp_f = b1;
    let mut dp_u = sc.next_u32().unwrap();

    for _ in 1..n {
        let v = sc.next_u32().unwrap();
        let next_f = b1 + dp_f.min(dp_u + p);
        let next_u = v + dp_u.min(dp_f + p);
        dp_f = next_f;
        dp_u = next_u;
    }

    println!("{}", dp_f.min(dp_u) + n);
}
