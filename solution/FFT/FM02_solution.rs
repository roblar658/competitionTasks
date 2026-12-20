use std::io::{self, Read, Write};

const MOD: u64 = 998_244_353;
const ROOT: u64 = 3;

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    #[inline]
    fn next_word(&mut self) -> &'a [u8] {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos] > b' ' {
            self.pos += 1;
        }
        &self.bytes[start..self.pos]
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.skip_ws();
        let b = self.bytes;
        let len = b.len();
        let mut val = 0u64;
        while self.pos < len && b[self.pos] > b' ' {
            val = val * 10 + (b[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        val
    }
}

#[inline]
fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
    let mut res = 1u64;
    base %= MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base) % MOD;
        }
        base = (base * base) % MOD;
        exp >>= 1;
    }
    res
}

#[inline]
fn add_mod(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= MOD { s - MOD } else { s }
}

#[inline]
fn sub_mod(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + MOD - b }
}

fn ntt_radix4(a: &mut [u64], inv: bool) {
    let n = a.len();
    if n <= 1 {
        return;
    }
    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }

    let j_ntt = if inv {
        MOD - mod_pow(ROOT, (MOD - 1) >> 2)
    } else {
        mod_pow(ROOT, (MOD - 1) >> 2)
    };

    let bits = n.trailing_zeros();
    let mut len: usize;
    if bits & 1 == 1 {
        // First radix-2 stage (size 2, twiddle = 1)
        let mut i = 0;
        while i < n {
            let u = a[i];
            let v = a[i + 1];
            a[i] = add_mod(u, v);
            a[i + 1] = sub_mod(u, v);
            i += 2;
        }
        len = 8;
    } else {
        len = 4;
    }

    let mut w1 = vec![1u64; n >> 2];
    let mut w2 = vec![1u64; n >> 2];
    let mut w3 = vec![1u64; n >> 2];

    while len <= n {
        let q = len >> 2;
        let mut wlen = mod_pow(ROOT, (MOD - 1) / (len as u64));
        if inv {
            wlen = mod_pow(wlen, MOD - 2);
        }
        let mut cur = 1u64;
        for k in 0..q {
            w1[k] = cur;
            let c2 = (cur * cur) % MOD;
            w2[k] = c2;
            w3[k] = (c2 * cur) % MOD;
            cur = (cur * wlen) % MOD;
        }

        let mut i = 0;
        while i < n {
            let i0 = i;
            let i1 = i + q;
            let i2 = i + (q << 1);
            let i3 = i + q * 3;
            for k in 0..q {
                let x0 = a[i0 + k];
                let x1 = (a[i1 + k] * w2[k]) % MOD;
                let x2 = (a[i2 + k] * w1[k]) % MOD;
                let x3 = (a[i3 + k] * w3[k]) % MOD;

                let s0 = add_mod(x0, x1);
                let d0 = sub_mod(x0, x1);
                let s1 = add_mod(x2, x3);
                let d1 = (sub_mod(x2, x3) * j_ntt) % MOD;

                a[i0 + k] = add_mod(s0, s1);
                a[i1 + k] = add_mod(d0, d1);
                a[i2 + k] = sub_mod(s0, s1);
                a[i3 + k] = sub_mod(d0, d1);
            }
            i += len;
        }
        len <<= 2;
    }

    if inv {
        let inv_n = mod_pow(n as u64, MOD - 2);
        for x in a.iter_mut() {
            *x = (*x * inv_n) % MOD;
        }
    }
}

#[inline]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0;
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
    if buf.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&buf);
    let mode = sc.next_word();
    let inv = mode == b"INV";
    let n = sc.next_u64() as usize;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        a.push(sc.next_u64() % MOD);
    }

    ntt_radix4(&mut a, inv);

    let mut out = Vec::with_capacity(n * 10);
    for (i, &v) in a.iter().enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        push_u64(&mut out, v);
    }
    out.push(b'\n');
    io::stdout().write_all(&out).unwrap();
}

