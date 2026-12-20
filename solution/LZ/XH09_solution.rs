use std::io::{self, Read};

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut start = 0usize;
    while start < input.len() && input[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut end = input.len();
    while end > start && input[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    let s = &input[start..end];
    let n = s.len();
    if n == 0 {
        return;
    }
    if n == 1 {
        println!("1 0 0");
        return;
    }

    // Suffix Automaton + O(N) two-pointer LPF walk
    let max_st = 2 * n;
    let mut trans = vec![[-1i32; 26]; max_st];
    let mut link = vec![-1i32; max_st];
    let mut slen = vec![0usize; max_st];
    let mut fpos = vec![-1i32; max_st];

    let mut last: usize = 0;
    let mut sz: usize = 1;

    for (i, &b) in s.iter().enumerate() {
        let ch = (b - b'a') as usize;
        let cur = sz;
        sz += 1;
        slen[cur] = slen[last] + 1;
        fpos[cur] = i as i32;

        let mut p = last as i32;
        while p != -1 {
            let pu = p as usize;
            if trans[pu][ch] != -1 {
                break;
            }
            trans[pu][ch] = cur as i32;
            p = link[pu];
        }

        if p == -1 {
            link[cur] = 0;
        } else {
            let pu = p as usize;
            let q = trans[pu][ch] as usize;
            if slen[pu] + 1 == slen[q] {
                link[cur] = q as i32;
            } else {
                let clone = sz;
                sz += 1;
                slen[clone] = slen[pu] + 1;
                trans[clone] = trans[q];
                link[clone] = link[q];
                fpos[clone] = fpos[q];
                while p != -1 {
                    let up = p as usize;
                    if trans[up][ch] != q as i32 {
                        break;
                    }
                    trans[up][ch] = clone as i32;
                    p = link[up];
                }
                link[q] = clone as i32;
                link[cur] = clone as i32;
            }
        }
        last = cur;
    }

    let mut lpf = vec![0usize; n];
    let mut state: usize = 0;
    let mut r: usize = 0;
    let mut cur_len: usize = 0;
    let mut max_lpf: usize = 0;
    let mut sum_lpf: u64 = 0;

    for i in 0..n {
        if r < i {
            r = i;
        }
        while r < n {
            let ch = (s[r] - b'a') as usize;
            let nxt = trans[state][ch] as usize;
            if (fpos[nxt] as usize) < r {
                state = nxt;
                r += 1;
                cur_len += 1;
            } else {
                break;
            }
        }
        lpf[i] = cur_len;
        if cur_len > max_lpf {
            max_lpf = cur_len;
        }
        sum_lpf += cur_len as u64;
        if cur_len > 0 {
            cur_len -= 1;
            let lk = link[state] as usize;
            if cur_len == slen[lk] {
                state = lk;
            }
        }
    }

    let mut factors: usize = 0;
    let mut pos: usize = 0;
    while pos < n {
        factors += 1;
        let step = lpf[pos];
        pos += if step > 0 { step } else { 1 };
    }

    println!("{} {} {}", factors, max_lpf, sum_lpf);
}
