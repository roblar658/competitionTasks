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
        let mut x = 0i32;
        while self.pos < len && self.buf[self.pos] >= b'0' && self.buf[self.pos] <= b'9' {
            x = x * 10 + (self.buf[self.pos] - b'0') as i32;
            self.pos += 1;
        }
        x
    }
}

#[inline(always)]
fn rgb_to_cbcr(r: i32, g: i32, b: i32) -> (i32, i32) {
    let cb = ((131584 - 173 * r - 339 * g + 512 * b) >> 10).min(255);
    let cr = ((131584 + 512 * r - 429 * g - 83 * b) >> 10).min(255);
    (cb, cr)
}

#[inline(always)]
fn sse4(a: i32, b: i32, c: i32, d: i32) -> i64 {
    let avg = (a + b + c + d + 2) >> 2;
    let d0 = (a - avg) as i64;
    let d1 = (b - avg) as i64;
    let d2 = (c - avg) as i64;
    let d3 = (d - avg) as i64;
    d0 * d0 + d1 * d1 + d2 * d2 + d3 * d3
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let mut sc = Scanner { buf: &buf, pos: 0 };

    let rows = sc.next_i32() as usize;
    let cols = sc.next_i32() as usize;
    let hr = rows >> 1;
    let hc = cols >> 1;

    let mut row0_cb = [0i32; 128];
    let mut row0_cr = [0i32; 128];

    let mut tot_cb: i64 = 0;
    let mut tot_cr: i64 = 0;
    let mut best_sse: i64 = -1;
    let mut best_br: usize = 0;
    let mut best_bc: usize = 0;

    for br in 0..hr {
        for c in 0..cols {
            let r = sc.next_i32();
            let g = sc.next_i32();
            let b = sc.next_i32();
            let (cb, cr) = rgb_to_cbcr(r, g, b);
            row0_cb[c] = cb;
            row0_cr[c] = cr;
        }
        for bc in 0..hc {
            let c0 = bc << 1;
            let r2 = sc.next_i32();
            let g2 = sc.next_i32();
            let b2 = sc.next_i32();
            let (cb2, cr2) = rgb_to_cbcr(r2, g2, b2);

            let r3 = sc.next_i32();
            let g3 = sc.next_i32();
            let b3 = sc.next_i32();
            let (cb3, cr3) = rgb_to_cbcr(r3, g3, b3);

            let scb = sse4(row0_cb[c0], row0_cb[c0 + 1], cb2, cb3);
            let scr = sse4(row0_cr[c0], row0_cr[c0 + 1], cr2, cr3);
            tot_cb += scb;
            tot_cr += scr;
            let blk = scb + scr;
            if blk > best_sse {
                best_sse = blk;
                best_br = br;
                best_bc = bc;
            }
        }
    }

    let out = format!("{tot_cb} {tot_cr} {best_br} {best_bc} {best_sse}\n");
    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
