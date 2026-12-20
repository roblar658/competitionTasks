use std::io::{self, Read, Write};

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let s = std::str::from_utf8(&input).unwrap().trim().as_bytes();
    let n = s.len();

    if n == 1 {
        let out = [s[0], b'\n', b'0', b'\n'];
        io::stdout().lock().write_all(&out).unwrap();
        return;
    }

    let mut sa = vec![0usize; n];
    let mut rnk: Vec<usize> = s.iter().map(|&b| (b - b'A') as usize).collect();
    let mut tmp = vec![0usize; n];
    let mut cnt = vec![0usize; n.max(26)];

    for &r in &rnk {
        cnt[r] += 1;
    }
    for i in 1..26 {
        cnt[i] += cnt[i - 1];
    }
    for i in (0..n).rev() {
        let r = rnk[i];
        cnt[r] -= 1;
        sa[cnt[r]] = i;
    }

    let mut classes = 1usize;
    tmp[sa[0]] = 0;
    for i in 1..n {
        if rnk[sa[i]] != rnk[sa[i - 1]] {
            classes += 1;
        }
        tmp[sa[i]] = classes - 1;
    }
    std::mem::swap(&mut rnk, &mut tmp);

    let mut p = vec![0usize; n];
    let mut k = 1usize;
    while k < n && classes < n {
        for i in 0..n {
            p[i] = if sa[i] >= k { sa[i] - k } else { sa[i] + n - k };
        }
        cnt[..classes].fill(0);
        for &pi in &p {
            cnt[rnk[pi]] += 1;
        }
        for i in 1..classes {
            cnt[i] += cnt[i - 1];
        }
        for i in (0..n).rev() {
            let pi = p[i];
            let r = rnk[pi];
            cnt[r] -= 1;
            sa[cnt[r]] = pi;
        }
        tmp[sa[0]] = 0;
        classes = 1;
        for i in 1..n {
            let a = sa[i];
            let b = sa[i - 1];
            let a2 = if a + k < n { a + k } else { a + k - n };
            let b2 = if b + k < n { b + k } else { b + k - n };
            if rnk[a] != rnk[b] || rnk[a2] != rnk[b2] {
                classes += 1;
            }
            tmp[a] = classes - 1;
        }
        std::mem::swap(&mut rnk, &mut tmp);
        k <<= 1;
    }

    if classes < n {
        let mut i = 0usize;
        while i < n {
            let mut j = i + 1;
            let ri = rnk[sa[i]];
            while j < n && rnk[sa[j]] == ri {
                j += 1;
            }
            if j - i > 1 {
                sa[i..j].sort_unstable();
            }
            i = j;
        }
    }

    let mut out = Vec::with_capacity(n + 16);
    let mut primary = 0usize;
    for (idx, &sh) in sa.iter().enumerate() {
        if sh == 0 {
            primary = idx;
            out.push(s[n - 1]);
        } else {
            out.push(s[sh - 1]);
        }
    }
    out.push(b'\n');
    out.extend_from_slice(primary.to_string().as_bytes());
    out.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&out).unwrap();
}
