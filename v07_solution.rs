use std::io::{self, Read, Write};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Pair {
    cp: [u32; 2],   // 8 bytes
    bits: [u64; 2], // 16 bytes (totalt 24 bytes, 0 padding)
}

struct FmIndex<'a> {
    l_str: &'a [u8],
    num_pairs: usize,
    pairs: Vec<Pair>,
    first_l: [u32; 26],
    first_r: [u32; 26],
}

impl<'a> FmIndex<'a> {
    fn new(l_str: &'a [u8]) -> Self {
        let n = l_str.len();
        let num_pairs = (n >> 7) + 1;
        let mut pairs = vec![Pair::default(); 26 * num_pairs];

        for (i, &ch) in l_str.iter().enumerate() {
            let c = ch.wrapping_sub(b'A') as usize;
            if c < 26 {
                let p = unsafe { pairs.get_unchecked_mut(c * num_pairs + (i >> 7)) };
                p.bits[(i >> 6) & 1] |= 1u64 << (i & 63);
            }
        }

        let mut first_l = [0u32; 26];
        let mut first_r = [0u32; 26];
        let mut acc = 1u32; // '$' sorterer strengt før 'A'–'Z'
        for c in 0..26 {
            first_l[c] = acc;
            let row = &mut pairs[c * num_pairs..(c + 1) * num_pairs];
            for p in row.iter_mut() {
                p.cp[0] = acc;
                acc += p.bits[0].count_ones();
                p.cp[1] = acc;
                acc += p.bits[1].count_ones();
            }
            first_r[c] = acc;
        }

        Self {
            l_str,
            num_pairs,
            pairs,
            first_l,
            first_r,
        }
    }

    #[inline(always)]
    fn rank(&self, c: usize, pos: u32) -> u32 {
        let p = pos as usize;
        let pair = unsafe { self.pairs.get_unchecked(c * self.num_pairs + (p >> 7)) };
        let half = (p >> 6) & 1;
        let mask = (1u64 << (p & 63)) - 1;
        pair.cp[half] + (pair.bits[half] & mask).count_ones()
    }

    #[inline(always)]
    fn count_range(&self, c: usize, l: u32, r: u32) -> u32 {
        if (l >> 6) == (r >> 6) {
            let p = l as usize;
            let pair = unsafe { self.pairs.get_unchecked(c * self.num_pairs + (p >> 7)) };
            let mask = ((1u64 << (r & 63)) - 1) ^ ((1u64 << (l & 63)) - 1);
            (pair.bits[(p >> 6) & 1] & mask).count_ones()
        } else {
            self.rank(c, r) - self.rank(c, l)
        }
    }
}

#[inline(always)]
fn next_token<'a>(buf: &'a [u8], cur: &mut usize) -> Option<&'a [u8]> {
    let n = buf.len();
    let mut i = *cur;
    while i < n && unsafe { *buf.get_unchecked(i) } <= b' ' {
        i += 1;
    }
    if i >= n {
        *cur = i;
        return None;
    }
    let start = i;
    while i < n && unsafe { *buf.get_unchecked(i) } > b' ' {
        i += 1;
    }
    *cur = i;
    Some(&buf[start..i])
}

#[inline(always)]
fn push_u32(buf: &mut Vec<u8>, mut x: u32) {
    if x < 10 {
        buf.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 10];
    let mut i = 10;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    buf.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::with_capacity(1 << 19);
    io::stdin().lock().read_to_end(&mut raw).unwrap();

    let mut cur = 0;
    let Some(l_str) = next_token(&raw, &mut cur) else { return };
    let Some(q_tok) = next_token(&raw, &mut cur) else { return };
    let q = q_tok.iter().fold(0usize, |a, &b| a * 10 + (b - b'0') as usize);

    let fm = FmIndex::new(l_str);
    let mut pair_cache = [(u32::MAX, 0u32); 26 * 26]; // 5,4 KB på stack (L1-cache)
    let mut out = Vec::with_capacity(q * 4);

    for _ in 0..q {
        let Some(p) = next_token(&raw, &mut cur) else { break };
        let plen = p.len();
        let c0 = p[plen - 1].wrapping_sub(b'A') as usize;
        if c0 >= 26 {
            out.extend_from_slice(b"0\n");
            continue;
        }
        if plen == 1 {
            push_u32(&mut out, fm.first_r[c0] - fm.first_l[c0]);
            out.push(b'\n');
            continue;
        }

        let c1 = p[plen - 2].wrapping_sub(b'A') as usize;
        if c1 >= 26 {
            out.extend_from_slice(b"0\n");
            continue;
        }
        let k2 = c1 * 26 + c0;
        let (mut l, mut r) = pair_cache[k2];
        if l == u32::MAX {
            l = fm.first_l[c0];
            r = fm.first_r[c0];
            if l < r {
                l = fm.rank(c1, l);
                r = fm.rank(c1, r);
            }
            pair_cache[k2] = (l, r);
        }

        if plen == 2 || l == r {
            push_u32(&mut out, r - l);
            out.push(b'\n');
            continue;
        }

        let mut i = plen - 2;
        while i > 1 {
            i -= 1;
            let ch = unsafe { *p.get_unchecked(i) };
            let c = ch.wrapping_sub(b'A') as usize;
            if c >= 26 {
                l = 0;
                r = 0;
                break;
            }
            if r - l == 1 {
                if unsafe { *l_str.get_unchecked(l as usize) } != ch {
                    l = 0;
                    r = 0;
                    break;
                }
                l = fm.rank(c, l);
                r = l + 1;
            } else {
                l = fm.rank(c, l);
                r = fm.rank(c, r);
                if l == r {
                    break;
                }
            }
        }

        let ans = if l == r {
            0
        } else {
            let ch = unsafe { *p.get_unchecked(0) };
            let c = ch.wrapping_sub(b'A') as usize;
            if c >= 26 {
                0
            } else if r - l == 1 {
                (unsafe { *l_str.get_unchecked(l as usize) } == ch) as u32
            } else {
                fm.count_range(c, l, r)
            }
        };

        push_u32(&mut out, ans);
        out.push(b'\n');
    }

    io::stdout().lock().write_all(&out).unwrap();
}
