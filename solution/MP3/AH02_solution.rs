use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut val = 0u64;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as u64;
            self.pos += 1;
        }
        val
    }
}

const A_SF: [u64; 16] = [
    1024, 1448, 2048, 2896, 4096, 5792, 8192, 11585,
    16384, 23170, 32768, 46340, 65536, 92681, 131072, 185363,
];
const BASE8: [u64; 8] = [256, 280, 304, 332, 362, 396, 430, 470];
const MULTS: [u64; 12] = [3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191];

struct Band {
    mask: u64,
    vals: Vec<u64>,
    wts: Vec<u64>,
    suf_w: Vec<u64>,
    pref_x2: Vec<u64>,
    max_x: u64,
}

#[inline]
fn band_bits(band: &Band, dh: u64, s: usize) -> u64 {
    let mx = band.max_x;
    if mx == 0 {
        return 0;
    }
    let a = A_SF[s];
    let am1 = a - 1;
    let t0 = (dh + am1) / a;
    if t0 > mx {
        return 0;
    }
    let mut lo = band.vals.partition_point(|&v| v < t0);
    let mut bits = 3 * band.suf_w[lo];
    let n = band.vals.len();
    for &mult in &MULTS {
        let t = (mult * dh + am1) / a;
        if t > mx {
            break;
        }
        lo += band.vals[lo..n].partition_point(|&v| v < t);
        bits += band.suf_w[lo] << 1;
    }
    bits
}

#[inline]
fn band_dist(band: &Band, d: u64, dh: u64, s: usize) -> u64 {
    let mx = band.max_x;
    if mx == 0 {
        return 0;
    }
    let a = A_SF[s];
    let ah = a >> 1;
    let t1 = (dh + a - 1) / a;
    if t1 > mx {
        return *band.pref_x2.last().unwrap();
    }
    let lo = band.vals.partition_point(|&v| v < t1);
    let mut dist = band.pref_x2[lo];
    let n = band.vals.len();
    for i in lo..n {
        let x = band.vals[i];
        let mut q = (x * a + dh) / d;
        if q > 8191 {
            q = 8191;
        }
        let x_hat = (q * d + ah) / a;
        let diff = x.abs_diff(x_hat);
        dist += band.wts[i] * diff * diff;
    }
    dist
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&input);

    let b_cnt = sc.next_u64() as usize;
    let r_target = sc.next_u64();
    let max_iter = sc.next_u64() as usize;

    let mut d_g = [0u64; 256];
    let mut d_half = [0u64; 256];
    for g in 0..256 {
        let d = BASE8[g & 7] << (g >> 3);
        d_g[g] = d;
        d_half[g] = d >> 1;
    }

    let mut bands = Vec::with_capacity(b_cnt);
    let mut total_m = 0u64;
    let mut raw = Vec::new();
    for _ in 0..b_cnt {
        let m = sc.next_u64() as usize;
        let mask = sc.next_u64();
        total_m += m as u64;
        raw.clear();
        for _ in 0..m {
            let x = sc.next_u64();
            if x > 0 {
                raw.push(x);
            }
        }
        raw.sort_unstable();
        let mut vals = Vec::new();
        let mut wts = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let v = raw[i];
            let mut j = i + 1;
            while j < raw.len() && raw[j] == v {
                j += 1;
            }
            vals.push(v);
            wts.push((j - i) as u64);
            i = j;
        }
        let n = vals.len();
        let mut suf_w = vec![0u64; n + 1];
        let mut acc = 0u64;
        for k in (0..n).rev() {
            acc += wts[k];
            suf_w[k] = acc;
        }
        let mut pref_x2 = vec![0u64; n + 1];
        let mut acc2 = 0u64;
        for k in 0..n {
            acc2 += wts[k] * vals[k] * vals[k];
            pref_x2[k + 1] = acc2;
        }
        let max_x = if n > 0 { vals[n - 1] } else { 0 };
        bands.push(Band {
            mask,
            vals,
            wts,
            suf_w,
            pref_x2,
            max_x,
        });
    }

    let mut sf = vec![0usize; b_cnt];
    let mut sf_overhead = 0u64;
    let mut bb_cache = vec![0u64; b_cnt];
    let mut dist_cache = vec![0u64; b_cnt];
    let mut changed: Vec<usize> = (0..b_cnt).collect();
    let mut u_list: Vec<usize> = Vec::with_capacity(b_cnt);

    let eval_bits = |g: usize, sf: &[usize], sf_oh: u64| -> u64 {
        let dh = d_half[g];
        let mut tot = total_m + sf_oh;
        for b in 0..b_cnt {
            tot += band_bits(&bands[b], dh, sf[b]);
        }
        tot
    };

    let mut g_cur = 0usize;
    let mut prev_g = usize::MAX;
    let mut final_iter = 1usize;
    let mut final_g = 0usize;
    let mut final_bits = 0u64;
    let mut final_masked = 0usize;

    for it in 1..=max_iter {
        let cur_bits;
        if it == 1 {
            if eval_bits(0, &sf, sf_overhead) <= r_target {
                g_cur = 0;
            } else {
                let mut lo = 1usize;
                let mut hi = 255usize;
                while lo < hi {
                    let mid = (lo + hi) >> 1;
                    if eval_bits(mid, &sf, sf_overhead) <= r_target {
                        hi = mid;
                    } else {
                        lo = mid + 1;
                    }
                }
                g_cur = lo;
            }
            let dh = d_half[g_cur];
            let mut tot = total_m + sf_overhead;
            for b in 0..b_cnt {
                let bb = band_bits(&bands[b], dh, sf[b]);
                bb_cache[b] = bb;
                tot += bb;
            }
            cur_bits = tot;
        } else {
            let dh = d_half[g_cur];
            for &b in &changed {
                bb_cache[b] = band_bits(&bands[b], dh, sf[b]);
            }
            let mut tot = total_m + sf_overhead;
            for b in 0..b_cnt {
                tot += bb_cache[b];
            }
            if tot > r_target && g_cur < 255 {
                let mut step = 1usize;
                let mut lo = g_cur + 1;
                let mut hi = (g_cur + step).min(255);
                while hi < 255 && eval_bits(hi, &sf, sf_overhead) > r_target {
                    lo = hi + 1;
                    step <<= 1;
                    hi = (g_cur + step).min(255);
                }
                while lo < hi {
                    let mid = (lo + hi) >> 1;
                    if eval_bits(mid, &sf, sf_overhead) <= r_target {
                        hi = mid;
                    } else {
                        lo = mid + 1;
                    }
                }
                g_cur = lo;
                let dh2 = d_half[g_cur];
                tot = total_m + sf_overhead;
                for b in 0..b_cnt {
                    let bb = band_bits(&bands[b], dh2, sf[b]);
                    bb_cache[b] = bb;
                    tot += bb;
                }
            }
            cur_bits = tot;
        }

        let d = d_g[g_cur];
        let dh = d_half[g_cur];
        if g_cur != prev_g {
            for b in 0..b_cnt {
                dist_cache[b] = band_dist(&bands[b], d, dh, sf[b]);
            }
            prev_g = g_cur;
        } else {
            for &b in &changed {
                dist_cache[b] = band_dist(&bands[b], d, dh, sf[b]);
            }
        }

        u_list.clear();
        let mut masked = 0usize;
        for b in 0..b_cnt {
            if dist_cache[b] <= bands[b].mask {
                masked += 1;
            } else if sf[b] < 15 {
                u_list.push(b);
            }
        }

        final_iter = it;
        final_g = g_cur;
        final_bits = cur_bits;
        final_masked = masked;

        if u_list.is_empty() || it == max_iter || cur_bits > r_target {
            break;
        }

        changed.clear();
        for &b in &u_list {
            if sf[b] == 0 {
                sf_overhead += 4;
            }
            sf[b] += 1;
            changed.push(b);
        }
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{} {} {} {}", final_iter, final_g, final_bits, final_masked).unwrap();
    for b in 0..b_cnt {
        if b > 0 {
            write!(out, " ").unwrap();
        }
        write!(out, "{}", sf[b]).unwrap();
    }
    writeln!(out).unwrap();
}
