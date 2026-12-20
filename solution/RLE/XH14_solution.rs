use std::io::{self, Read};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn skip_ws(&mut self) {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
    }

    fn next_u64(&mut self) -> Option<u64> {
        self.skip_ws();
        let len = self.buf.len();
        if self.pos >= len {
            return None;
        }
        let mut val: u64 = 0;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        Some(val)
    }

    fn next_char(&mut self) -> u8 {
        self.skip_ws();
        let b = self.buf[self.pos];
        self.pos += 1;
        while self.pos < self.buf.len() && self.buf[self.pos] > b' ' {
            self.pos += 1;
        }
        b - b'A'
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let rt = match sc.next_u64() {
        Some(v) => v as usize,
        None => return,
    };
    let rp = sc.next_u64().unwrap() as usize;

    let mut t_ch = Vec::with_capacity(rt);
    let mut t_len = Vec::with_capacity(rt);
    for _ in 0..rt {
        t_ch.push(sc.next_char());
        t_len.push(sc.next_u64().unwrap());
    }

    let mut p_ch = Vec::with_capacity(rp);
    let mut p_len = Vec::with_capacity(rp);
    for _ in 0..rp {
        p_ch.push(sc.next_char());
        p_len.push(sc.next_u64().unwrap());
    }

    if rt < rp {
        println!("0");
        return;
    }

    if rp == 1 {
        let pc = p_ch[0];
        let pl = p_len[0];
        let mut ans: u64 = 0;
        for i in 0..rt {
            if t_ch[i] == pc && t_len[i] >= pl {
                ans += t_len[i] - pl + 1;
            }
        }
        println!("{}", ans);
        return;
    }

    if rp == 2 {
        let (p0c, p0l) = (p_ch[0], p_len[0]);
        let (p1c, p1l) = (p_ch[1], p_len[1]);
        let mut ans: u64 = 0;
        for i in 0..rt - 1 {
            if t_ch[i] == p0c && t_ch[i + 1] == p1c && t_len[i] >= p0l && t_len[i + 1] >= p1l {
                ans += 1;
            }
        }
        println!("{}", ans);
        return;
    }

    // KMP on exact interior runs P[1..rp-1], scanning T[1..rt-1]
    let m = rp - 2;
    let mut mid = Vec::with_capacity(m);
    for i in 1..rp - 1 {
        mid.push((p_len[i] << 5) | (p_ch[i] as u64));
    }

    let mut pi = vec![0usize; m];
    let mut k = 0usize;
    for i in 1..m {
        let mi = mid[i];
        while k > 0 && mi != mid[k] {
            k = pi[k - 1];
        }
        if mi == mid[k] {
            k += 1;
        }
        pi[i] = k;
    }

    let (f_c, f_l) = (p_ch[0], p_len[0]);
    let (l_c, l_l) = (p_ch[rp - 1], p_len[rp - 1]);
    let mut ans: u64 = 0;
    let mut q = 0usize;

    for i in 1..rt - 1 {
        let tk = (t_len[i] << 5) | (t_ch[i] as u64);
        while q > 0 && tk != mid[q] {
            q = pi[q - 1];
        }
        if tk == mid[q] {
            q += 1;
            if q == m {
                let left = i - m;
                let right = i + 1;
                if t_ch[left] == f_c
                    && t_ch[right] == l_c
                    && t_len[left] >= f_l
                    && t_len[right] >= l_l
                {
                    ans += 1;
                }
                q = pi[q - 1];
            }
        }
    }

    println!("{}", ans);
}
