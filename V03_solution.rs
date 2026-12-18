use std::io::{self, Read, Write};

const EMPTY: u32 = u32::MAX;

trait Sym: Copy + Eq {
    fn idx(self) -> usize;
}

impl Sym for u8 {
    #[inline(always)]
    fn idx(self) -> usize {
        self as usize
    }
}

impl Sym for u32 {
    #[inline(always)]
    fn idx(self) -> usize {
        self as usize
    }
}

/// Finner minste periode som deler `s.len()` i O(N) med KMP-prefiksfunksjon.
fn smallest_period(s: &[u8]) -> usize {
    let n = s.len();
    let mut pi = vec![0u32; n];
    let mut j = 0usize;
    for i in 1..n {
        while j > 0 && s[i] != s[j] {
            j = pi[j - 1] as usize;
        }
        if s[i] == s[j] {
            j += 1;
            pi[i] = j as u32;
        }
    }
    let p = n - pi[n - 1] as usize;
    if n % p == 0 { p } else { n }
}

/// Finner startindeksen til den leksikografisk minste sykliske rotasjonen i O(N).
fn min_rotation(s: &[u8]) -> usize {
    let n = s.len();
    let (mut i, mut j, mut k) = (0, 1, 0);
    while i < n && j < n && k < n {
        let a = s[if i + k < n { i + k } else { i + k - n }];
        let b = s[if j + k < n { j + k } else { j + k - n }];
        if a == b {
            k += 1;
        } else {
            if a > b {
                i += k + 1;
            } else {
                j += k + 1;
            }
            if i == j {
                j += 1;
            }
            k = 0;
        }
    }
    i.min(j)
}

#[inline(always)]
fn bkt_heads(counts: &[u32], bkt: &mut [usize]) {
    let mut sum = 0usize;
    for (dst, &cnt) in bkt.iter_mut().zip(counts) {
        *dst = sum;
        sum += cnt as usize;
    }
}

#[inline(always)]
fn bkt_tails(counts: &[u32], bkt: &mut [usize]) {
    let mut sum = 0usize;
    for (dst, &cnt) in bkt.iter_mut().zip(counts) {
        sum += cnt as usize;
        *dst = sum;
    }
}

#[inline(always)]
fn induce_l<T: Sym>(s: &[T], sa: &mut [u32], t: &[u8], counts: &[u32], bkt: &mut [usize]) {
    bkt_heads(counts, bkt);
    for i in 0..s.len() {
        let p = sa[i];
        if p != EMPTY && p > 0 {
            let j = (p - 1) as usize;
            if t[j] == 0 {
                let c = s[j].idx();
                sa[bkt[c]] = j as u32;
                bkt[c] += 1;
            }
        }
    }
}

#[inline(always)]
fn induce_s<T: Sym>(s: &[T], sa: &mut [u32], t: &[u8], counts: &[u32], bkt: &mut [usize]) {
    bkt_tails(counts, bkt);
    for i in (0..s.len()).rev() {
        let p = sa[i];
        if p != EMPTY && p > 0 {
            let j = (p - 1) as usize;
            if t[j] == 1 {
                let c = s[j].idx();
                bkt[c] -= 1;
                sa[bkt[c]] = j as u32;
            }
        }
    }
}

/// In-place O(N) SA-IS. Krever at `s[s.len() - 1]` er unik og minst (0).
fn sais<T: Sym>(s: &[T], sa: &mut [u32], k: usize) {
    let n = s.len();
    if n == 1 {
        sa[0] = 0;
        return;
    }
    if n == 2 {
        sa[0] = 1;
        sa[1] = 0;
        return;
    }

    // 1 = S-type, 0 = L-type
    let mut t = vec![0u8; n];
    t[n - 1] = 1;
    for i in (0..n - 1).rev() {
        let a = s[i].idx();
        let b = s[i + 1].idx();
        t[i] = u8::from(a < b || (a == b && t[i + 1] == 1));
    }

    let mut counts = vec![0u32; k];
    for &c in s {
        counts[c.idx()] += 1;
    }

    let mut bkt = vec![0usize; k];

    // Runde 1: plasser LMS-suffikser og induser S/L for å sortere LMS-delstrenger
    sa.fill(EMPTY);
    bkt_tails(&counts, &mut bkt);
    for i in 1..n {
        if t[i] == 1 && t[i - 1] == 0 {
            let c = s[i].idx();
            bkt[c] -= 1;
            sa[bkt[c]] = i as u32;
        }
    }
    induce_l(s, sa, &t, &counts, &mut bkt);
    induce_s(s, sa, &t, &counts, &mut bkt);

    // Kompaktér sorterte LMS-indekser til sa[0..n1]
    let mut n1 = 0usize;
    for i in 0..n {
        let p = sa[i] as usize;
        if p > 0 && t[p] == 1 && t[p - 1] == 0 {
            sa[n1] = p as u32;
            n1 += 1;
        }
    }
    if n1 <= 1 {
        return;
    }

    // Navngi LMS-delstrenger i sa[n1..n] (bruker at ingen LMS-indekser er naboer)
    sa[n1..n].fill(EMPTY);
    let mut name = 0u32;
    let mut prev = sa[0] as usize;
    sa[n1 + (prev >> 1)] = 0;

    for i in 1..n1 {
        let cur = sa[i] as usize;
        let mut diff = false;
        for d in 0..n {
            if s[prev + d] != s[cur + d] || t[prev + d] != t[cur + d] {
                diff = true;
                break;
            } else if d > 0
                && ((t[prev + d] == 1 && t[prev + d - 1] == 0)
                    || (t[cur + d] == 1 && t[cur + d - 1] == 0))
            {
                break;
            }
        }
        if diff {
            name += 1;
            prev = cur;
        }
        sa[n1 + (cur >> 1)] = name;
    }

    // Kompaktér redusert streng s1 til sa[n - n1 .. n]
    let mut j = n;
    for i in (n1..n).rev() {
        let v = sa[i];
        if v != EMPTY {
            j -= 1;
            sa[j] = v;
        }
    }

    // Sorter s1 rekursivt (gjenbruker sa[0..n1] som output-buffer) eller via invers permutasjon
    let alpha1 = (name + 1) as usize;
    if alpha1 < n1 {
        let (sa_low, s1) = sa.split_at_mut(n - n1);
        sais(s1, &mut sa_low[..n1], alpha1);
    } else {
        for i in 0..n1 {
            let r = sa[n - n1 + i] as usize;
            sa[r] = i as u32;
        }
    }

    // Map sorterte LMS-rangeringer tilbake til posisjoner i s
    let mut j = n - n1;
    for i in 1..n {
        if t[i] == 1 && t[i - 1] == 0 {
            sa[j] = i as u32;
            j += 1;
        }
    }
    for i in 0..n1 {
        sa[i] = sa[n - n1 + sa[i] as usize];
    }

    // Runde 2: plasser korrekt sorterte LMS-suffikser og gjør endelig induced sort
    sa[n1..n].fill(EMPTY);
    bkt_tails(&counts, &mut bkt);
    for i in (0..n1).rev() {
        let p = sa[i];
        sa[i] = EMPTY;
        let c = s[p as usize].idx();
        bkt[c] -= 1;
        sa[bkt[c]] = p;
    }
    induce_l(s, sa, &t, &counts, &mut bkt);
    induce_s(s, sa, &t, &counts, &mut bkt);
}

fn main() {
    let mut buf = Vec::with_capacity(100_005);
    io::stdin().lock().read_to_end(&mut buf).unwrap();

    let start = buf
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(buf.len());
    let end = buf
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map_or(start, |i| i + 1);
    let s = &buf[start..end];
    if s.is_empty() {
        return;
    }

    let n = s.len();
    let p = smallest_period(s);
    if p == 1 {
        let mut out = Vec::with_capacity(n + 3);
        out.extend_from_slice(s);
        out.extend_from_slice(b"\n0\n");
        io::stdout().lock().write_all(&out).unwrap();
        return;
    }

    let k = n / p;
    let base = &s[..p];
    let m = min_rotation(base);

    // Rotér base til Lyndon-ord og map A-Z -> 1..=26, med 0-sentinel bakerst
    let mut t = Vec::with_capacity(p + 1);
    t.extend(base[m..].iter().map(|&c| c - 64));
    t.extend(base[..m].iter().map(|&c| c - 64));
    t.push(0);

    let mut sa = vec![0u32; p + 1];
    sais(&t, &mut sa, 27);

    let target = (if m == 0 { 0 } else { p - m }) as u32;
    let mut bwt = Vec::with_capacity(n + 16);
    let mut primary = 0usize;

    for (idx, &pos) in sa[1..].iter().enumerate() {
        if pos == target {
            primary = idx * k;
        }
        let ch = if pos == 0 {
            t[p - 1]
        } else {
            t[pos as usize - 1]
        } + 64;
        if k == 1 {
            bwt.push(ch);
        } else {
            bwt.resize(bwt.len() + k, ch);
        }
    }

    bwt.push(b'\n');
    writeln!(&mut bwt, "{primary}").unwrap();
    io::stdout().lock().write_all(&bwt).unwrap();
}
