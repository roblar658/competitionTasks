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
    fn next_u64(&mut self) -> Option<u64> {
        while self.pos < self.buf.len() && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= self.buf.len() {
            return None;
        }
        let mut v = 0u64;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            v = v * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        Some(v)
    }
}

#[inline(always)]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
    if x < 10 {
        out.push(b'0' + x as u8);
        return;
    }
    let mut tmp = [0u8; 20];
    let mut i = 20;
    while x > 0 {
        i -= 1;
        tmp[i] = b'0' + (x % 10) as u8;
        x /= 10;
    }
    out.extend_from_slice(&tmp[i..]);
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);
    let Some(k) = sc.next_u64() else { return };
    let k = k as usize;
    let m = sc.next_u64().unwrap();

    let mut f = Vec::with_capacity(k);
    let mut s = 0u64;
    for _ in 0..k {
        let v = sc.next_u64().unwrap();
        f.push(v);
        s += v;
    }

    let s128 = s as u128;
    let m128 = m as u128;
    let mut q = vec![0u64; k];
    let mut rem = vec![0u64; k];
    let mut cur = 0u64;
    let mut max_q = 1u64;
    for i in 0..k {
        let prod = (f[i] as u128) * m128;
        let mut qv = (prod / s128) as u64;
        if qv == 0 {
            qv = 1;
        }
        q[i] = qv;
        rem[i] = (prod % s128) as u64;
        cur += qv;
        if qv > max_q {
            max_q = qv;
        }
    }

    if cur < m {
        let deficit = (m - cur) as usize;
        let mut keys = Vec::with_capacity(k);
        for i in 0..k {
            // Pack (-rem, -f, i) into single u64 (s <= 256e6 < 2^28, f <= 1e6 < 2^20, i < 256)
            let key = ((s - rem[i]) << 28) | ((1_000_000 - f[i]) << 8) | (i as u64);
            keys.push(key);
        }
        keys.sort_unstable();
        for &key in keys.iter().take(deficit) {
            q[(key & 255) as usize] += 1;
        }
    } else if cur > m {
        // Exact O(K log M) water-filling reduction
        let excess = cur - m;
        let mut lo = 1u64;
        let mut hi = max_q;
        while lo < hi {
            let mid = (lo + hi) >> 1;
            let mut removed = 0u64;
            for &qi in &q {
                if qi > mid {
                    removed += qi - mid;
                }
            }
            if removed <= excess {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let mut left = excess;
        let mut cands = Vec::with_capacity(k);
        for i in 0..k {
            if q[i] > lo {
                left -= q[i] - lo;
                q[i] = lo;
                cands.push((rem[i], k - i, i));
            } else if q[i] == lo {
                cands.push((rem[i], k - i, i));
            }
        }
        if left > 0 {
            cands.sort_unstable();
            for &(_, _, idx) in cands.iter().take(left as usize) {
                q[idx] -= 1;
            }
        }
    }

    let mut out = Vec::with_capacity(k * 7 + 4);
    for (i, &v) in q.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_u64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().lock().write_all(&out).unwrap();
}
