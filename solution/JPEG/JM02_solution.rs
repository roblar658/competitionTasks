use std::fmt::Write as FmtWrite;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i32(&mut self) -> i32 {
        let b = self.buf;
        let n = b.len();
        let mut i = self.pos;
        while i < n && b[i] <= b' ' {
            i += 1;
        }
        let mut neg = false;
        if i < n && b[i] == b'-' {
            neg = true;
            i += 1;
        }
        let mut v = 0i32;
        while i < n && b[i] > b' ' {
            v = v * 10 + (b[i] - b'0') as i32;
            i += 1;
        }
        self.pos = i;
        if neg { -v } else { v }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let m_blocks = sc.next_i32() as usize;
    let s_scans = sc.next_i32() as usize;

    // ge_mask[b * m_blocks + m]: bit (k - 1) is 1 iff |c[m][k]| >= (1 << b), b in 0..=10
    let mut ge_mask = vec![0u64; 11 * m_blocks];
    let mut col_nz: Vec<Vec<u16>> = vec![Vec::new(); 64];
    let mut col_sse = [0u64; 64];
    let mut col_ge_cnt = [[0u64; 64]; 11];

    for m in 0..m_blocks {
        let mut local = [0u64; 10];
        for k0 in 0..63 {
            let v = sc.next_i32().unsigned_abs() as u16;
            if v != 0 {
                let k = k0 + 1;
                col_nz[k].push(v);
                col_sse[k] += (v as u64) * (v as u64);
                let top = (16 - v.leading_zeros()) as usize; // 1..=10
                let bit = 1u64 << k0;
                for b in 0..top {
                    local[b] |= bit;
                    col_ge_cnt[b][k] += 1;
                }
            }
        }
        for b in 0..10 {
            ge_mask[b * m_blocks + m] = local[b];
        }
    }

    let mut total_sse: u64 = col_sse.iter().sum();
    let mut out = String::with_capacity(s_scans * 32);

    for _ in 0..s_scans {
        let ss = sc.next_i32() as usize;
        let se = sc.next_i32() as usize;
        let ah = sc.next_i32() as usize;
        let al = sc.next_i32() as usize;

        let width = se - ss + 1;
        let band_mask: u64 = (if width == 64 { u64::MAX } else { (1u64 << width) - 1 }) << (ss - 1);
        let masks_al = &ge_mask[al * m_blocks..(al + 1) * m_blocks];

        let mut tokens: u64 = 0;
        let mut eobn_runs: u64 = 0;
        let mut eobrun: u32 = 0;
        let refine_bits: u64;

        if ah == 0 {
            refine_bits = 0;
            let ss_m2 = ss as isize - 2;
            for &mask in masks_al {
                let sig = mask & band_mask;
                if sig == 0 {
                    eobrun += 1;
                    if eobrun == 16383 {
                        tokens += 1;
                        eobn_runs += 1;
                        eobrun = 0;
                    }
                } else {
                    if eobrun > 0 {
                        tokens += 1;
                        eobn_runs += 1;
                        eobrun = 0;
                    }
                    let k_last = (64 - sig.leading_zeros()) as usize;
                    if k_last - ss < 16 {
                        tokens += sig.count_ones() as u64;
                    } else {
                        let mut cnt = sig.count_ones() as u64;
                        let mut prev = ss_m2;
                        let mut rem = sig;
                        while rem != 0 {
                            let p = rem.trailing_zeros() as isize;
                            let gap = p - prev - 1;
                            if gap >= 16 {
                                cnt += (gap >> 4) as u64;
                            }
                            prev = p;
                            rem &= rem - 1;
                        }
                        tokens += cnt;
                    }
                    if k_last < se {
                        eobrun += 1;
                    }
                }
            }
        } else {
            let mut rb: u64 = 0;
            for k in ss..=se {
                rb += col_ge_cnt[al][k];
            }
            refine_bits = rb;
            let masks_ah = &ge_mask[ah * m_blocks..(ah + 1) * m_blocks];
            let ss_m2 = ss as isize - 2;
            for m in 0..m_blocks {
                let ml = masks_al[m] & band_mask;
                let nsig = ml ^ (masks_ah[m] & band_mask);
                if nsig == 0 {
                    eobrun += 1;
                    if eobrun == 16383 {
                        tokens += 1;
                        eobn_runs += 1;
                        eobrun = 0;
                    }
                } else {
                    if eobrun > 0 {
                        tokens += 1;
                        eobn_runs += 1;
                        eobrun = 0;
                    }
                    let k_new = (64 - nsig.leading_zeros()) as usize;
                    if k_new - ss < 16 {
                        tokens += nsig.count_ones() as u64;
                    } else {
                        let mut cnt = nsig.count_ones() as u64;
                        let zero_mask = band_mask ^ ml;
                        let mut prev = ss_m2;
                        let mut rem = nsig;
                        while rem != 0 {
                            let p = rem.trailing_zeros() as isize;
                            if p - prev > 16 {
                                let lo_mask = if prev < 0 { 0u64 } else { (1u64 << (prev + 1)) - 1 };
                                let between = ((1u64 << p) - 1) ^ lo_mask;
                                let z = (zero_mask & between).count_ones();
                                if z >= 16 {
                                    cnt += (z >> 4) as u64;
                                }
                            }
                            prev = p;
                            rem &= rem - 1;
                        }
                        tokens += cnt;
                    }
                    if k_new < se {
                        eobrun += 1;
                    }
                }
            }
        }

        if eobrun > 0 {
            tokens += 1;
            eobn_runs += 1;
        }

        if al == 0 {
            for k in ss..=se {
                total_sse -= col_sse[k];
                col_sse[k] = 0;
            }
        } else {
            let rem_mask = (1u16 << al) - 1;
            for k in ss..=se {
                let mut ns: u64 = 0;
                for &v in &col_nz[k] {
                    let r = (v & rem_mask) as u64;
                    ns += r * r;
                }
                total_sse = total_sse + ns - col_sse[k];
                col_sse[k] = ns;
            }
        }

        let _ = writeln!(out, "{} {} {} {}", tokens, eobn_runs, refine_bits, total_sse);
    }

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
