use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let k: usize = match it.next() {
        Some(v) => v.parse().unwrap(),
        None => return,
    };
    let p: u32 = it.next().unwrap().parse().unwrap();
    let m: u64 = 1u64 << p;
    let x_scale: u64 = 1u64 << (32 - p);
    const SHIFT: u32 = 44;
    let one_shift: u128 = 1u128 << SHIFT;

    let mut mf_tbl = [0u64; 91];
    let mut c_tbl = [0u64; 91];
    let mut xm_tbl = [0u64; 91];
    let mut rcp_tbl = [0u64; 91];

    let mut cum = 0u64;
    for _ in 0..k {
        let ch = it.next().unwrap().as_bytes()[0] as usize;
        let f: u64 = it.next().unwrap().parse().unwrap();
        mf_tbl[ch] = m - f;
        c_tbl[ch] = cum;
        xm_tbl[ch] = x_scale * f;
        rcp_tbl[ch] = ((one_shift + (f as u128) - 1) / (f as u128)) as u64;
        cum += f;
    }

    let msg = it.next().unwrap().as_bytes();
    let mut xs = [65536u64; 4];
    let mut words: Vec<u16> = Vec::with_capacity(msg.len());

    let mut lane = msg.len().wrapping_sub(1) & 3;
    for &ch_b in msg.iter().rev() {
        let ch = ch_b as usize;
        let mut x = xs[lane];
        if x >= xm_tbl[ch] {
            words.push((x & 0xFFFF) as u16);
            x >>= 16;
        }
        let q = ((x as u128 * rcp_tbl[ch] as u128) >> SHIFT) as u64;
        xs[lane] = x + q * mf_tbl[ch] + c_tbl[ch];
        lane = lane.wrapping_sub(1) & 3;
    }

    let mut out = String::with_capacity(64 + words.len() * 6);
    use std::fmt::Write as _;
    let _ = writeln!(out, "{} {} {} {} {}", xs[0], xs[1], xs[2], xs[3], words.len());
    if !words.is_empty() {
        for (i, &w) in words.iter().rev().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            let _ = write!(out, "{}", w);
        }
        out.push('\n');
    }
    io::stdout().write_all(out.as_bytes()).unwrap();
}
