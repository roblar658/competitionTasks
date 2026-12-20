from bisect import bisect_left
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    r = int(data[0])
    q = int(data[1])

    totals = [0] * 26
    raw_st = [[] for _ in range(26)]
    raw_en = [[] for _ in range(26)]
    raw_cum = [[] for _ in range(26)]

    pos = 0
    idx = 2
    for _ in range(r):
        ci = data[idx][0] - 65
        cnt = int(data[idx + 1])
        idx += 2
        raw_st[ci].append(pos)
        nxt = pos + cnt
        raw_en[ci].append(nxt)
        raw_cum[ci].append(totals[ci])
        totals[ci] += cnt
        pos = nxt

    n = pos
    c_tbl = [0] * 26
    acc = 0
    for c in range(26):
        c_tbl[c] = acc
        acc += totals[c]

    st_arr = [None] * 91
    en_arr = [None] * 91
    off_arr = [None] * 91
    aft_arr = [None] * 91
    c_lo = [0] * 91
    c_hi = [0] * 91

    for c in range(26):
        base = c_tbl[c]
        rs = raw_st[c]
        re = raw_en[c]
        rc = raw_cum[c]
        ch = 65 + c
        st_arr[ch] = [-1] + rs + [n + 1]
        en_arr[ch] = [0] + re
        off_arr[ch] = [base] + [base + cu - s for s, cu in zip(rs, rc)]
        aft_arr[ch] = [base] + [base + cu + (e - s) for s, e, cu in zip(rs, re, rc)]
        c_lo[ch] = base
        c_hi[ch] = base + totals[c]

    bl = bisect_left
    cache2 = {}
    out = []
    out_append = out.append

    for qi in range(q):
        pat = data[idx + qi]
        plen = len(pat)
        last_ch = pat[-1]
        lo = c_lo[last_ch]
        hi = c_hi[last_ch]
        if lo >= hi:
            out_append("0")
            continue
        if plen == 1:
            out_append(str(hi - lo))
            continue

        # Fast-path 2-char suffix memoization
        c2 = pat[-2]
        key2 = (c2 << 7) | last_ch
        rng2 = cache2.get(key2)
        if rng2 is None:
            st = st_arr[c2]
            en = en_arr[c2]
            off = off_arr[c2]
            aft = aft_arr[c2]
            jl = bl(st, lo) - 1
            nlo = off[jl] + lo if lo < en[jl] else aft[jl]
            jh = jl if hi <= st[jl + 1] else bl(st, hi, jl + 1) - 1
            nhi = off[jh] + hi if hi < en[jh] else aft[jh]
            rng2 = (nlo, nhi)
            cache2[key2] = rng2
        lo, hi = rng2
        if lo >= hi:
            out_append("0")
            continue

        for p_i in range(plen - 3, -1, -1):
            ch = pat[p_i]
            st = st_arr[ch]
            en = en_arr[ch]
            off = off_arr[ch]
            aft = aft_arr[ch]

            jl = bl(st, lo) - 1
            lo = off[jl] + lo if lo < en[jl] else aft[jl]
            jh = jl if hi <= st[jl + 1] else bl(st, hi, jl + 1) - 1
            hi = off[jh] + hi if hi < en[jh] else aft[jh]

            if lo >= hi:
                lo = hi
                break
        out_append(str(hi - lo))

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
