use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline(always)]
    fn next_usize(&mut self) -> Option<usize> {
        let n = self.buf.len();
        while self.pos < n && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= n {
            return None;
        }
        let mut x = 0usize;
        while self.pos < n && self.buf[self.pos] > b' ' {
            x = x * 10 + (self.buf[self.pos] - b'0') as usize;
            self.pos += 1;
        }
        Some(x)
    }
}

#[inline(always)]
fn push_u32(out: &mut Vec<u8>, mut x: u32) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 10];
    let mut i = 10;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 20);
    io::stdin().lock().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(m) = sc.next_usize() else { return };
    let n = sc.next_usize().unwrap();

    // Dual zero-init 64-bit word bitsets + mini Fenwick trees (matching Python winner V07 cand#3)
    let nb_o = (m >> 6) + 1;
    let nb_f = (n >> 6) + 1;
    let mut w_o = vec![0u64; nb_o];
    let mut w_f = vec![0u64; nb_f];
    let sz_o = nb_o + 1;
    let sz_f = nb_f + 1;
    let mut bit_o = vec![0i32; sz_o];
    let mut bit_f = vec![0i32; sz_f];
    let mut pos = vec![0usize; m + 1];

    let mut moved: i32 = 0;
    let mut ts: usize = 0;
    let mut prev_sym: usize = usize::MAX;
    let mut out = Vec::with_capacity(n * 7 + 4);

    for i in 0..n {
        let sym = sc.next_usize().unwrap();
        if i > 0 {
            out.push(b' ');
        }
        if sym == prev_sym {
            out.push(b'0');
            continue;
        }
        prev_sym = sym;
        let p = pos[sym];
        let rank: i32;
        if p == 0 {
            let s0 = sym - 1;
            let b = s0 >> 6;
            let mask = (1u64 << (s0 & 63)) - 1;
            let mut rem = (w_o[b] & mask).count_ones() as i32;
            let mut k = b;
            while k > 0 {
                rem += bit_o[k];
                k &= k - 1;
            }
            rank = moved + s0 as i32 - rem;

            w_o[b] |= 1u64 << (s0 & 63);
            let mut k = b + 1;
            while k < sz_o {
                bit_o[k] += 1;
                k += k & k.wrapping_neg();
            }
            moved += 1;
        } else {
            let p0 = p - 1;
            let b = p0 >> 6;
            let mask = (1u64 << (p0 & 63)) - 1;
            let mut le = (w_f[b] & mask).count_ones() as i32 + 1;
            let mut k = b;
            while k > 0 {
                le += bit_f[k];
                k &= k - 1;
            }
            rank = moved - le;

            w_f[b] ^= 1u64 << (p0 & 63);
            let mut k = b + 1;
            while k < sz_f {
                bit_f[k] -= 1;
                k += k & k.wrapping_neg();
            }
        }

        push_u32(&mut out, rank as u32);

        ts += 1;
        pos[sym] = ts;
        let t0 = ts - 1;
        let bt = t0 >> 6;
        w_f[bt] |= 1u64 << (t0 & 63);
        let mut k = bt + 1;
        while k < sz_f {
            bit_f[k] += 1;
            k += k & k.wrapping_neg();
        }
    }

    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
