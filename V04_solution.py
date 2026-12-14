import sys
from itertools import accumulate, repeat


def solve() -> None:
    raw = sys.stdin.buffer.read().lstrip()
    if not raw:
        return

    nl1 = raw.find(b"\n")
    nl2 = raw.find(b"\n", nl1 + 1)
    L = raw[:nl1].strip()
    q = int(raw[nl1 + 1 : nl2])
    rest = raw[nl2 + 1 :]
    n = len(L)

    count = L.count
    rest_find = rest.find
    first_l = [0] * 91
    first_r = [0] * 91

    # L har nøyaktig én '$', som alltid sorterer først
    total = 1
    active = []
    for c in range(65, 91):
        cnt = count(c)
        if cnt:
            first_l[c] = total
            first_r[c] = total + cnt
            active.append((c, total))
            total += cnt
            if total == n:
                break

    sigma = len(active)
    if sigma <= 4 and len(rest) > 20000:
        shift = 5  # B = 32 (best for tette alfabeter som DNA)
    elif sigma <= 8:
        shift = 6  # B = 64
    else:
        shift = 7  # B = 128 (halverer byggetid og holder tabellen i L2-cache)

    block = 1 << shift
    mask = -block
    t_mid = block << 1
    t_end = block << 3

    starts = range(0, n, block)
    ends = range(block, n + block, block)
    zeros = [0] * (len(starts) + 1)
    occ = [zeros] * 91

    for c, base in active:
        if rest_find(c) != -1:
            occ[c] = list(
                accumulate(map(count, repeat(c), starts, ends), initial=base)
            )

    patterns = rest.split()
    if len(patterns) > q:
        del patterns[q:]

    out = []
    append = out.append

    if sigma <= 4 and q >= 64:
        # 6-tegns 4-ær suffiks-cache (5460 noder) for små alfabeter som DNA
        cm = [4096] * 91
        icm = [0] * sigma
        occ_s = [zeros] * sigma
        memo_l = [-1] * 5460
        memo_r = [0] * 5460
        for idx, (c, _) in enumerate(active):
            cm[c] = idx
            icm[idx] = c
            occ_s[idx] = occ[c]
            memo_l[idx] = first_l[c]
            memo_r[idx] = first_r[c]

        BASE = (0, 0, 4, 20, 84, 340, 1364)

        def get_memo(d: int, k: int) -> tuple[int, int]:
            stack = []
            while True:
                idx = BASE[d] + k
                l = memo_l[idx]
                if l != -1:
                    r = memo_r[idx]
                    break
                sk = (d - 1) << 1
                stack.append((idx, k >> sk))
                k &= (1 << sk) - 1
                d -= 1
            for idx, code in reversed(stack):
                if l < r:
                    c = icm[code]
                    diff = r - l
                    if diff == 1:
                        if L[l] == c:
                            l = occ_s[code][l >> shift] + count(c, l & mask, l)
                            r = l + 1
                        else:
                            l = r = 0
                    elif diff <= t_mid:
                        d_cnt = count(c, l, r)
                        if d_cnt:
                            l = occ_s[code][l >> shift] + count(c, l & mask, l)
                            r = l + d_cnt
                        else:
                            l = r = 0
                    else:
                        cp = occ_s[code]
                        l = cp[l >> shift] + count(c, l & mask, l)
                        r = cp[r >> shift] + count(c, r & mask, r)
                memo_l[idx] = l
                memo_r[idx] = r
            return l, r

        for p in patterns:
            plen = len(p)
            if plen == 1:
                append(first_r[p[0]] - first_l[p[0]])
                continue
            if plen < 6:
                k = 0
                for c in p:
                    k = (k << 2) | cm[c]
                    if k >= 4096:
                        break
                else:
                    idx = BASE[plen] + k
                    l = memo_l[idx]
                    if l != -1:
                        append(memo_r[idx] - l)
                    else:
                        l, r = get_memo(plen, k)
                        append(r - l)
                    continue
                append(0)
                continue

            k = (
                (cm[p[-6]] << 10)
                | (cm[p[-5]] << 8)
                | (cm[p[-4]] << 6)
                | (cm[p[-3]] << 4)
                | (cm[p[-2]] << 2)
                | cm[p[-1]]
            )
            if k >= 4096:
                append(0)
                continue
            idx = 1364 + k
            l = memo_l[idx]
            if l != -1:
                r = memo_r[idx]
            else:
                l, r = get_memo(6, k)
            if plen == 6 or l == r:
                append(r - l)
                continue

            if plen > 7:
                if r - l == 1:
                    for c in p[-7:0:-1]:
                        if L[l] != c:
                            append(0)
                            break
                        l = occ[c][l >> shift] + count(c, l & mask, l)
                    else:
                        append(1 if L[l] == p[0] else 0)
                    continue
                it = iter(p[-7:0:-1])
                for c in it:
                    diff = r - l
                    if diff <= t_mid:
                        if diff == 1:
                            if L[l] != c:
                                l = r = 0
                                break
                            l = occ[c][l >> shift] + count(c, l & mask, l)
                            for c in it:
                                if L[l] != c:
                                    l = r = 0
                                    break
                                l = occ[c][l >> shift] + count(c, l & mask, l)
                            else:
                                r = l + 1
                            break
                        d_cnt = count(c, l, r)
                        if not d_cnt:
                            l = r = 0
                            break
                        l = occ[c][l >> shift] + count(c, l & mask, l)
                        r = l + d_cnt
                    else:
                        cp = occ[c]
                        l = cp[l >> shift] + count(c, l & mask, l)
                        r = cp[r >> shift] + count(c, r & mask, r)
                        if l == r:
                            break
                if l == r:
                    append(0)
                    continue

            c = p[0]
            diff = r - l
            if diff == 1:
                append(1 if L[l] == c else 0)
            elif diff <= t_end:
                append(count(c, l, r))
            else:
                cp = occ[c]
                append(
                    (cp[r >> shift] + count(c, r & mask, r))
                    - (cp[l >> shift] + count(c, l & mask, l))
                )
    else:
        # 2-tegns (864) + 3-tegns (27 488) flat suffiks-cache via (c & 31)
        pair_l = [-1] * 864
        pair_r = [0] * 864
        tri_l = [-1] * 27488
        tri_r = [0] * 27488

        for p in patterns:
            plen = len(p)
            if plen == 1:
                append(first_r[p[0]] - first_l[p[0]])
                continue

            c1 = p[-1]
            c2 = p[-2]
            k2 = ((c2 & 31) << 5) | (c1 & 31)

            if plen == 2:
                l = pair_l[k2]
                if l != -1:
                    append(pair_r[k2] - l)
                    continue
                l = first_l[c1]
                r = first_r[c1]
                if l < r:
                    diff = r - l
                    if diff <= t_mid:
                        d_cnt = count(c2, l, r)
                        if d_cnt:
                            l = occ[c2][l >> shift] + count(c2, l & mask, l)
                            r = l + d_cnt
                        else:
                            l = r = 0
                    else:
                        cp = occ[c2]
                        l = cp[l >> shift] + count(c2, l & mask, l)
                        r = cp[r >> shift] + count(c2, r & mask, r)
                pair_l[k2] = l
                pair_r[k2] = r
                append(r - l)
                continue

            c3 = p[-3]
            k3 = ((c3 & 31) << 10) | k2
            l = tri_l[k3]
            if l != -1:
                r = tri_r[k3]
            else:
                l = pair_l[k2]
                if l != -1:
                    r = pair_r[k2]
                else:
                    l = first_l[c1]
                    r = first_r[c1]
                    if l < r:
                        diff = r - l
                        if diff <= t_mid:
                            d_cnt = count(c2, l, r)
                            if d_cnt:
                                l = occ[c2][l >> shift] + count(c2, l & mask, l)
                                r = l + d_cnt
                            else:
                                l = r = 0
                        else:
                            cp = occ[c2]
                            l = cp[l >> shift] + count(c2, l & mask, l)
                            r = cp[r >> shift] + count(c2, r & mask, r)
                    pair_l[k2] = l
                    pair_r[k2] = r
                if l < r:
                    diff = r - l
                    if diff == 1:
                        if L[l] == c3:
                            l = occ[c3][l >> shift] + count(c3, l & mask, l)
                            r = l + 1
                        else:
                            l = r = 0
                    elif diff <= t_mid:
                        d_cnt = count(c3, l, r)
                        if d_cnt:
                            l = occ[c3][l >> shift] + count(c3, l & mask, l)
                            r = l + d_cnt
                        else:
                            l = r = 0
                    else:
                        cp = occ[c3]
                        l = cp[l >> shift] + count(c3, l & mask, l)
                        r = cp[r >> shift] + count(c3, r & mask, r)
                tri_l[k3] = l
                tri_r[k3] = r

            if plen == 3 or l == r:
                append(r - l)
                continue

            if plen > 4:
                if r - l == 1:
                    for c in p[-4:0:-1]:
                        if L[l] != c:
                            append(0)
                            break
                        l = occ[c][l >> shift] + count(c, l & mask, l)
                    else:
                        append(1 if L[l] == p[0] else 0)
                    continue
                it = iter(p[-4:0:-1])
                for c in it:
                    diff = r - l
                    if diff <= t_mid:
                        if diff == 1:
                            if L[l] != c:
                                l = r = 0
                                break
                            l = occ[c][l >> shift] + count(c, l & mask, l)
                            for c in it:
                                if L[l] != c:
                                    l = r = 0
                                    break
                                l = occ[c][l >> shift] + count(c, l & mask, l)
                            else:
                                r = l + 1
                            break
                        d_cnt = count(c, l, r)
                        if not d_cnt:
                            l = r = 0
                            break
                        l = occ[c][l >> shift] + count(c, l & mask, l)
                        r = l + d_cnt
                    else:
                        cp = occ[c]
                        l = cp[l >> shift] + count(c, l & mask, l)
                        r = cp[r >> shift] + count(c, r & mask, r)
                        if l == r:
                            break
                if l == r:
                    append(0)
                    continue

            c = p[0]
            diff = r - l
            if diff == 1:
                append(1 if L[l] == c else 0)
            elif diff <= t_end:
                append(count(c, l, r))
            else:
                cp = occ[c]
                append(
                    (cp[r >> shift] + count(c, r & mask, r))
                    - (cp[l >> shift] + count(c, l & mask, l))
                )

    if out:
        sys.stdout.write("\n".join(map(str, out)) + "\n")


if __name__ == "__main__":
    solve()
