use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline(always)]
    fn skip_ws(&mut self) {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline(always)]
    fn next_i32(&mut self) -> i32 {
        self.skip_ws();
        let len = self.buf.len();
        let neg = self.buf[self.pos] == b'-';
        if neg {
            self.pos += 1;
        }
        let mut x = 0i32;
        while self.pos < len && self.buf[self.pos] >= b'0' && self.buf[self.pos] <= b'9' {
            x = x * 10 + (self.buf[self.pos] - b'0') as i32;
            self.pos += 1;
        }
        if neg { -x } else { x }
    }

    #[inline(always)]
    fn next_byte(&mut self) -> u8 {
        self.skip_ws();
        let b = self.buf[self.pos];
        self.pos += 1;
        b
    }
}

#[inline(always)]
fn push_u32(out: &mut Vec<u8>, mut x: u32) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 10];
    let mut len = 0usize;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
    }
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner { buf: &buf, pos: 0 };

    let mut t = [0u32; 64];
    for v in &mut t {
        *v = sc.next_i32() as u32;
    }
    let mut c = [0i32; 64];
    for v in &mut c {
        *v = sc.next_i32();
    }

    let mut items = [(0u8, 0u32, 0u32); 63];
    let mut m = 0usize;
    for i in 1..64 {
        let a = c[i].unsigned_abs();
        if a == 0 {
            continue;
        }
        let ti = t[i];
        let mq: u8 = if a >= 128 {
            1
        } else {
            let s_max = (200 * a + 49) / ti;
            if s_max >= 5000 {
                1
            } else if s_max >= 100 {
                (5000 / (s_max + 1) + 1) as u8
            } else {
                (100 - (s_max >> 1)) as u8
            }
        };
        items[m] = (mq, ti, a);
        m += 1;
    }

    items[..m].sort_unstable_by_key(|x| x.0);

    let mut m_ans = [-1i32; 64];
    m_ans[0] = 1;
    for k in 1..=m {
        m_ans[k] = items[k - 1].0 as i32;
    }

    let mut n_done = [false; 101];
    let mut n_nz = [0u32; 101];
    let mut n_l1 = [0u32; 101];

    let q_num = sc.next_i32() as usize;
    let mut out = Vec::with_capacity(q_num * 12 + 16);

    for _ in 0..q_num {
        let op = sc.next_byte();
        let val = sc.next_i32() as usize;
        if op == b'M' {
            let ans = m_ans[val];
            if ans < 0 {
                out.extend_from_slice(b"-1\n");
            } else {
                push_u32(&mut out, ans as u32);
                out.push(b'\n');
            }
        } else {
            if !n_done[val] {
                let q = val as u32;
                let s = if q < 50 { 5000 / q } else { 200 - 2 * q };
                let mut nz = 0u32;
                let mut l1 = 0u32;
                for &(mq, ti, a) in &items[..m] {
                    if (mq as usize) > val {
                        break;
                    }
                    let qe = ((ti * s + 50) / 100).clamp(1, 255);
                    l1 += (a + (qe >> 1)) / qe;
                    nz += 1;
                }
                n_nz[val] = nz;
                n_l1[val] = l1;
                n_done[val] = true;
            }
            push_u32(&mut out, n_nz[val]);
            out.push(b' ');
            push_u32(&mut out, n_l1[val]);
            out.push(b'\n');
        }
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
