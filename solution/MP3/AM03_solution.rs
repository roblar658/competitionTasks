use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i32(&mut self) -> i32 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        let neg = p < len && b[p] == b'-';
        if neg {
            p += 1;
        }
        let mut val: i32 = 0;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as i32;
            p += 1;
        }
        self.pos = p;
        if neg { -val } else { val }
    }
}

#[inline]
fn push_i32(buf: &mut Vec<u8>, mut v: i32) {
    if v == 0 {
        buf.push(b'0');
        return;
    }
    if v < 0 {
        buf.push(b'-');
        v = -v;
    }
    let mut tmp = [0u8; 12];
    let mut n = 0usize;
    let mut u = v as u32;
    while u > 0 {
        tmp[n] = b'0' + (u % 10) as u8;
        u /= 10;
        n += 1;
    }
    while n > 0 {
        n -= 1;
        buf.push(tmp[n]);
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let b = sc.next_i32() as usize;
    let o_tone = sc.next_i32();
    let o_noise = sc.next_i32();
    let s_up = sc.next_i32();
    let s_down = sc.next_i32();

    let mut e = Vec::with_capacity(b);
    let mut base = Vec::with_capacity(b);
    let mut t_mask = Vec::with_capacity(b);

    let mut cur_fwd: i32 = i32::MIN / 2;
    for _ in 0..b {
        let ei = sc.next_i32();
        let ti = sc.next_i32();
        let athi = sc.next_i32();
        let bi = ei - if ti != 0 { o_tone } else { o_noise };
        cur_fwd = (cur_fwd - s_up).max(bi);
        e.push(ei);
        base.push(bi);
        t_mask.push(athi.max(cur_fwd));
    }

    let mut smr = vec![0i32; b];
    let mut cur_bwd: i32 = i32::MIN / 2;
    let mut masked: i32 = 0;
    for i in (0..b).rev() {
        let bi = base[i];
        cur_bwd = (cur_bwd - s_down).max(bi);
        let tm = t_mask[i].max(cur_bwd);
        t_mask[i] = tm;
        let s = e[i] - tm;
        smr[i] = s;
        if s <= 0 {
            masked += 1;
        }
    }

    let mut out = Vec::with_capacity(b * 14 + 32);
    push_i32(&mut out, masked);
    out.push(b' ');
    push_i32(&mut out, (b as i32) - masked);
    out.push(b'\n');

    for (i, &val) in t_mask.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i32(&mut out, val);
    }
    out.push(b'\n');

    for (i, &val) in smr.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_i32(&mut out, val);
    }
    out.push(b'\n');

    io::stdout().lock().write_all(&out).unwrap();
}
