use std::fmt::Write as _;
use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let r: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let q: usize = it.next().unwrap().parse().unwrap();

    let mut totals = [0u64; 26];
    let mut raw_st: [Vec<u64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut raw_en: [Vec<u64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut raw_cum: [Vec<u64>; 26] = std::array::from_fn(|_| Vec::new());

    let mut pos = 0u64;
    for _ in 0..r {
        let ci = (it.next().unwrap().as_bytes()[0] - b'A') as usize;
        let cnt: u64 = it.next().unwrap().parse().unwrap();
        raw_st[ci].push(pos);
        let nxt = pos + cnt;
        raw_en[ci].push(nxt);
        raw_cum[ci].push(totals[ci]);
        totals[ci] += cnt;
        pos = nxt;
    }
    let n = pos;

    let mut c_lo = [0u64; 26];
    let mut c_hi = [0u64; 26];
    let mut acc = 0u64;
    for c in 0..26 {
        c_lo[c] = acc;
        acc += totals[c];
        c_hi[c] = acc;
    }

    // Sentinel-padded arrays: st has leading 0-sentinel shifted by +1 using signed i64
    let mut st_arr: [Vec<i64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut en_arr: [Vec<u64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut off_arr: [Vec<i64>; 26] = std::array::from_fn(|_| Vec::new());
    let mut aft_arr: [Vec<u64>; 26] = std::array::from_fn(|_| Vec::new());

    for c in 0..26 {
        let base = c_lo[c];
        let m = raw_st[c].len();
        let mut st = Vec::with_capacity(m + 2);
        let mut en = Vec::with_capacity(m + 1);
        let mut off = Vec::with_capacity(m + 1);
        let mut aft = Vec::with_capacity(m + 1);
        st.push(-1i64);
        en.push(0u64);
        off.push(base as i64);
        aft.push(base);
        for i in 0..m {
            let s = raw_st[c][i];
            let e = raw_en[c][i];
            let cu = raw_cum[c][i];
            st.push(s as i64);
            en.push(e);
            off.push((base + cu) as i64 - s as i64);
            aft.push(base + cu + (e - s));
        }
        st.push((n + 1) as i64);
        st_arr[c] = st;
        en_arr[c] = en;
        off_arr[c] = off;
        aft_arr[c] = aft;
    }

    let mut cache2 = vec![(0u64, 0u64); 26 * 26];
    let mut has_cache2 = vec![false; 26 * 26];

    let mut out = String::with_capacity(q * 16);
    for _ in 0..q {
        let pat = it.next().unwrap().as_bytes();
        let plen = pat.len();
        let last_c = (pat[plen - 1] - b'A') as usize;
        let mut lo = c_lo[last_c];
        let mut hi = c_hi[last_c];
        if lo >= hi {
            out.push_str("0\n");
            continue;
        }
        if plen == 1 {
            let _ = writeln!(out, "{}", hi - lo);
            continue;
        }

        let c2 = (pat[plen - 2] - b'A') as usize;
        let key2 = c2 * 26 + last_c;
        if !has_cache2[key2] {
            let st = &st_arr[c2];
            let en = &en_arr[c2];
            let off = &off_arr[c2];
            let aft = &aft_arr[c2];
            let lo_i = lo as i64;
            let hi_i = hi as i64;
            let jl = st.partition_point(|&v| v < lo_i) - 1;
            let nlo = if lo < en[jl] { (off[jl] + lo_i) as u64 } else { aft[jl] };
            let jh = if hi_i <= st[jl + 1] {
                jl
            } else {
                jl + 1 + st[jl + 1..].partition_point(|&v| v < hi_i) - 1
            };
            let nhi = if hi < en[jh] { (off[jh] + hi_i) as u64 } else { aft[jh] };
            cache2[key2] = (nlo, nhi);
            has_cache2[key2] = true;
        }
        let (nlo, nhi) = cache2[key2];
        lo = nlo;
        hi = nhi;
        if lo >= hi {
            out.push_str("0\n");
            continue;
        }

        for &ch in pat[..plen - 2].iter().rev() {
            let ci = (ch - b'A') as usize;
            let st = &st_arr[ci];
            let en = &en_arr[ci];
            let off = &off_arr[ci];
            let aft = &aft_arr[ci];
            let lo_i = lo as i64;
            let hi_i = hi as i64;
            let jl = st.partition_point(|&v| v < lo_i) - 1;
            lo = if lo < en[jl] { (off[jl] + lo_i) as u64 } else { aft[jl] };
            let jh = if hi_i <= st[jl + 1] {
                jl
            } else {
                jl + 1 + st[jl + 1..].partition_point(|&v| v < hi_i) - 1
            };
            hi = if hi < en[jh] { (off[jh] + hi_i) as u64 } else { aft[jh] };
            if lo >= hi {
                lo = hi;
                break;
            }
        }
        let _ = writeln!(out, "{}", hi - lo);
    }

    io::stdout().write_all(out.as_bytes()).unwrap();
}
