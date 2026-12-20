from operator import eq as _eq, lt as _lt, mul as _mul, sub as _sub
import sys


def min_rotation(s: bytes, min_ch: int) -> int:
    n = len(s)
    i = s.find(min_ch)
    j = s.find(min_ch, i + 1)
    if j == -1:
        return i
    ss = s + s
    while True:
        k = 1
        if ss[i + 1] == ss[j + 1]:
            k = 2
            step = 2
            while k + step <= n and ss[i + k : i + k + step] == ss[j + k : j + k + step]:
                k += step
                step <<= 1
            while step > 1:
                step >>= 1
                if k + step <= n and ss[i + k : i + k + step] == ss[j + k : j + k + step]:
                    k += step
            if k >= n:
                return i if i < j else j
        if ss[i + k] > ss[j + k]:
            i = s.find(min_ch, i + k + 1)
            if i == -1:
                return j
            if i == j:
                i = s.find(min_ch, i + 1)
                if i == -1:
                    return j
        else:
            j = s.find(min_ch, j + k + 1)
            if j == -1:
                return i
            if i == j:
                j = s.find(min_ch, j + 1)
                if j == -1:
                    return i


def sais(s, k: int) -> list[int]:
    n = len(s)
    if n == 1:
        return [0]
    if n == 2:
        return [1, 0]

    it = iter(s)
    next(it)
    t = bytearray(map(_lt, s, it))
    t.append(1)

    it2 = iter(s)
    next(it2)
    eq = bytes(map(_eq, s, it2))
    pos = eq.find(1)
    while pos != -1:
        end = eq.find(0, pos)
        if t[end]:
            t[pos:end] = b"\x01" * (end - pos)
        pos = eq.find(1, end)

    lms = []
    lms_append = lms.append
    p_lms = t.find(b"\x00\x01")
    while p_lms != -1:
        lms_append(p_lms + 1)
        p_lms = t.find(b"\x00\x01", p_lms + 2)

    ms = list(map(_mul, s, t))
    s_s = [0, *ms]
    s_s.pop()
    s_l = [0, *map(_sub, s, ms)]
    s_l.pop()

    is_bytes = isinstance(s, bytes)
    if is_bytes:
        counts = [s.count(i) for i in range(k)]
    else:
        counts = [0] * k
        for c in s:
            counts[c] += 1

    bkt_start = [0] * k
    bkt_end = [0] * k
    acc = 0
    for i in range(k):
        bkt_start[i] = acc
        acc += counts[i]
        bkt_end[i] = acc

    m = len(lms)
    if m == 1:
        sorted_lms = lms
    elif m == 2:
        sorted_lms = [lms[1], lms[0]]
    else:
        it_lms = iter(lms)
        next(it_lms)
        if is_bytes:
            lms_subs = [s[a : b + 1] + b"\xff" for a, b in zip(lms, it_lms)]
            lms_subs.append(b"\x00\xff")
        else:
            end_mark = (k,)
            lms_subs = [tuple(s[a : b + 1]) + end_mark for a, b in zip(lms, it_lms)]
            lms_subs.append((0, k))

        uniq = sorted(set(lms_subs))
        u = len(uniq)
        rank_map = dict(zip(uniq, range(u)))
        s1 = list(map(rank_map.__getitem__, lms_subs))

        if u == m:
            sorted_lms = [0] * m
            for r, idx in zip(s1, lms):
                sorted_lms[r] = idx
        else:
            sa1 = sais(s1, u)
            sorted_lms = list(map(lms.__getitem__, sa1))

    sa = [0] * n
    bkt = bkt_end[:]
    for i in reversed(sorted_lms):
        c = s[i]
        pos = bkt[c] - 1
        bkt[c] = pos
        sa[pos] = i

    bkt = bkt_start[:]
    for i in sa:
        c = s_l[i]
        if c:
            pos = bkt[c]
            sa[pos] = i - 1
            bkt[c] = pos + 1

    bkt = bkt_end[:]
    for i in reversed(sa):
        c = s_s[i]
        if c:
            pos = bkt[c] - 1
            bkt[c] = pos
            sa[pos] = i - 1

    return sa


def solve() -> None:
    b = sys.stdin.buffer.readline().strip()
    if not b:
        return

    n = len(b)
    p = (b + b).find(b, 1)
    k = n // p
    if p == 1:
        sys.stdout.buffer.write(b + b"\n0\n")
        return

    base = b[:p]
    chars = [c for c in range(65, 91) if c in base]
    m = min_rotation(base, chars[0])
    t_bytes = base[m:] + base[:m] if m else base
    target = (p - m) % p

    trans = bytearray(256)
    for rank_c, ch in enumerate(chars, 1):
        trans[ch] = rank_c
    b_tr = t_bytes.translate(trans) + b"\x00"
    sa = sais(b_tr, len(chars) + 1)[1:]

    b_prev = t_bytes[-1:] + t_bytes[:-1]
    bwt_base = bytes(map(b_prev.__getitem__, sa))
    primary_p = sa.index(target)

    if k == 1:
        sys.stdout.buffer.write(bwt_base + f"\n{primary_p}\n".encode("ascii"))
    else:
        rep = {c: bytes([c]) * k for c in set(bwt_base)}
        out_bwt = b"".join(map(rep.__getitem__, bwt_base))
        sys.stdout.buffer.write(out_bwt + f"\n{primary_p * k}\n".encode("ascii"))


if __name__ == "__main__":
    solve()
