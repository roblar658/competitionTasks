use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline(always)]
    fn next_i32(&mut self) -> i32 {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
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
}

#[inline(always)]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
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

fn write_block(out: &mut Vec<u8>, blk: &[i32; 63]) {
    let mut first = true;
    let mut run = 0u32;
    for &v in blk.iter() {
        if v == 0 {
            run += 1;
        } else {
            while run >= 16 {
                if !first {
                    out.push(b' ');
                }
                first = false;
                out.extend_from_slice(b"15/0");
                run -= 16;
            }
            if !first {
                out.push(b' ');
            }
            first = false;
            push_u64(out, run as u64);
            out.push(b'/');
            let sz = 32 - v.unsigned_abs().leading_zeros();
            push_u64(out, sz as u64);
            run = 0;
        }
    }
    if run > 0 {
        if !first {
            out.push(b' ');
        }
        out.extend_from_slice(b"0/0");
    }
    out.push(b'\n');
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner { buf: &buf, pos: 0 };

    let k = sc.next_i32() as usize;
    let mut first_blk = [0i32; 63];
    let mut last_blk = [0i32; 63];

    let mut tot_nz: u64 = 0;
    let mut tot_zrl: u64 = 0;
    let mut tot_eob: u64 = 0;
    let mut tot_amp: u64 = 0;

    for b in 0..k {
        let mut run: u32 = 0;
        for i in 0..63 {
            let v = sc.next_i32();
            if b == 0 {
                first_blk[i] = v;
            }
            if b + 1 == k {
                last_blk[i] = v;
            }
            if v == 0 {
                run += 1;
            } else {
                tot_zrl += (run >> 4) as u64;
                tot_nz += 1;
                tot_amp += (32 - v.unsigned_abs().leading_zeros()) as u64;
                run = 0;
            }
        }
        if run > 0 {
            tot_eob += 1;
        }
    }

    let tot_tok = tot_nz + tot_zrl + tot_eob;
    let mut out = Vec::with_capacity(1024);
    push_u64(&mut out, tot_tok);
    out.push(b' ');
    push_u64(&mut out, tot_zrl);
    out.push(b' ');
    push_u64(&mut out, tot_eob);
    out.push(b' ');
    push_u64(&mut out, tot_amp);
    out.push(b'\n');
    write_block(&mut out, &first_blk);
    write_block(&mut out, &last_blk);

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
