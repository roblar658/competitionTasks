use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline(always)]
    fn next_abs_u64(&mut self) -> u64 {
        let b = self.bytes;
        let len = b.len();
        let mut p = self.pos;
        while p < len && b[p] <= b' ' {
            p += 1;
        }
        if p < len && b[p] == b'-' {
            p += 1;
        }
        let mut val = 0u64;
        while p < len && b[p] > b' ' {
            val = val * 10 + (b[p] - b'0') as u64;
            p += 1;
        }
        self.pos = p;
        val
    }
}

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();
    let mut sc = Scanner::new(&raw);

    let b_cnt = sc.next_abs_u64() as usize;
    let p_ms_scaled = 1000 * sc.next_abs_u64();

    let mut modes = String::with_capacity(b_cnt);
    let mut ms_bands = 0u64;
    let mut total_lr = 0u64;
    let mut total_chosen = 0u64;
    let mut total_sq = 0u64;

    for _ in 0..b_cnt {
        let k = sc.next_abs_u64() as usize;
        let mut lr_sum = 0u64;
        let mut max_sum = 0u64;
        let mut sq_sum = 0u64;
        for _ in 0..k {
            let l = sc.next_abs_u64();
            let r = sc.next_abs_u64();
            lr_sum += l + r;
            max_sum += if l >= r { l } else { r };
            sq_sum += l * l + r * r;
        }
        let lr_scaled = 1000 * lr_sum;
        let ms_scaled = p_ms_scaled + 1414 * max_sum;
        total_lr += lr_scaled;
        total_sq += sq_sum;
        if ms_scaled < lr_scaled {
            modes.push('M');
            ms_bands += 1;
            total_chosen += ms_scaled;
        } else {
            modes.push('L');
            total_chosen += lr_scaled;
        }
    }

    let mut out = String::with_capacity(b_cnt + 96);
    let _ = writeln!(
        out,
        "{}\n{} {} {} {}",
        modes,
        ms_bands,
        total_lr,
        total_chosen,
        total_sq << 1
    );
    io::stdout().write_all(out.as_bytes()).unwrap();
}
