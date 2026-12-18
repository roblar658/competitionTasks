from collections import deque
from itertools import chain
from operator import eq as _eq, lt as _lt, mul as _mul, sub as _sub
import struct
import sys

# A-Z (65..90) -> 1..26, sentinel = 0
_TRANS_AZ = bytes(i - 64 if 65 <= i <= 90 else 0 for i in range(256))


def min_rotation(s: bytes, min_ch: int) -> int:
    """Finner startindeksen til den leksikografisk minste rotasjonen (Lyndon-ord) i O(N)."""
    n = len(s)
    i = s.find(min_ch)
    j = s.find(min_ch, i + 1)
    if j == -1:
        return i

    ss = s + s
    while True:
        if ss[i + 1] != ss[j + 1]:
            k = 1
        else:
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


def _induced_sort(
    s,
    s_l: list[int],
    s_s: list[int],
    n: int,
    bkt_start: list[int],
    bkt_end: list[int],
    lms_list: list[int],
) -> list[int]:
    sa = [0] * n

    bkt = bkt_end[:]
    for i in reversed(lms_list):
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


def sais(s, k: int) -> list[int]:
    """1-pass O(N) SA-IS med C-akselerert S/L-klassifisering og spesialiserte list-oppslag."""
    n = len(s)
    if n == 1:
        return [0]
    if n == 2:
        return [1, 0]

    # S/L-klassifisering i C (ingen O(N) Python-løkke)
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

    # Finn alle LMS-posisjoner med C fastsearch
    lms = []
    lms_append = lms.append
    p_lms = t.find(b"\x00\x01")
    while p_lms != -1:
        lms_append(p_lms + 1)
        p_lms = t.find(b"\x00\x01", p_lms + 2)

    # Bygg s_s og s_l som list[int] (BINARY_SUBSCR_LIST_INT i _induced_sort)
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

    return _induced_sort(s, s_l, s_s, n, bkt_start, bkt_end, sorted_lms)


def sais_bytes(b_tr: bytes, k: int) -> list[int]:
    return sais(b_tr + b"\x00", k)[1:]


def bwt_lyndon(b: bytes, target: int, chars: list[int]) -> tuple[bytes, int]:
    p = len(b)
    b_prev = b[-1:] + b[:-1]

    if p <= 64:
        sa = sorted(range(p), key=lambda i: b[i:])
        return bytes(map(b_prev.__getitem__, sa)), sa.index(target)

    alpha = len(chars)
    if alpha >= 16:
        # 1-tegns bøtting (<= 27 bøtter, 0 ms nøkkeluttrekk) + 4-byte 1-limb nøkkel (< 2^29)
        b_tr = b.translate(_TRANS_AZ)
        k_alpha = 27
        bin_len = 1
        stride = 4
        init_off = 5

        bins = [[] for _ in range(27)]
        deque(map(list.append, map(bins.__getitem__, b_tr), range(p)), maxlen=0)
        target_bin = bins[b_tr[target]]

        non_empty = [bkt for bkt in bins if bkt]
        if max(map(len, non_empty)) > (p >> 2) and p > 512:
            sa = sais_bytes(b_tr, k_alpha)
            return bytes(map(b_prev.__getitem__, sa)), sa.index(target)

        m4 = (p + 3) >> 2
        b_pad4 = b_tr[1:] + b"\x00" * ((m4 << 2) + 4 - p)
        k_arr = [0] * (m4 << 2)
        unpack4 = struct.Struct(f">{m4}I").unpack_from
        for off in range(4):
            k_arr[off::4] = unpack4(b_pad4, off)
        del k_arr[p:]
    else:
        # Rangkomprimer til 1..alpha (<= 15) -> 8-byte >Q er garantert 2-limb (< 2^60)
        trans = bytearray(256)
        for rank_c, ch in enumerate(chars, 1):
            trans[ch] = rank_c
        b_tr = b.translate(trans)
        k_alpha = alpha + 1
        bin_len = 2
        stride = 8
        init_off = 10

        m2 = (p + 1) >> 1
        b_pad2 = b_tr + b"\x00" * ((m2 << 1) + 1 - p)
        b2 = [0] * (m2 << 1)
        unpack2 = struct.Struct(f">{m2}H").unpack_from
        b2[0::2] = unpack2(b_pad2, 0)
        b2[1::2] = unpack2(b_pad2, 1)
        del b2[p:]

        bins = [[] for _ in range((alpha << 8) + alpha + 1)]
        deque(map(list.append, map(bins.__getitem__, b2), range(p)), maxlen=0)
        target_bin = bins[b2[target]]

        non_empty = [bkt for bkt in bins if bkt]
        if max(map(len, non_empty)) > (p >> 2) and p > 512:
            sa = sais_bytes(b_tr, k_alpha)
            return bytes(map(b_prev.__getitem__, sa)), sa.index(target)

        m8 = (p + 7) >> 3
        b_pad8 = b_tr[2:] + b"\x00" * ((m8 << 3) + 9 - p)
        k_arr = [0] * (m8 << 3)
        unpack8 = struct.Struct(f">{m8}Q").unpack_from
        for off in range(8):
            k_arr[off::8] = unpack8(b_pad8, off)
        del k_arr[p:]

    # Sorter bøttene direkte på 1-limb/2-limb nøkler i C uten bit-pakking
    k_get = k_arr.__getitem__
    for bkt in non_empty:
        if len(bkt) > 1:
            bkt.sort(key=k_get)

    sa = list(chain.from_iterable(non_empty))

    # Finn kollisjoner i C uten liste-kopi av sk[1:]
    sk = list(map(k_get, sa))
    it_sk = iter(sk)
    next(it_sk)
    eq = bytearray(map(_eq, sk, it_sk))

    target_base = 0
    target_end = 0
    off = -1
    for bkt in non_empty:
        blen = len(bkt)
        if bkt is target_bin:
            target_base = off + 1
            target_end = target_base + blen
        off += blen
        if off < p - 1:
            eq[off] = 0

    pos = eq.find(1)
    if pos == -1:
        return (
            bytes(map(b_prev.__getitem__, sa)),
            sa.index(target, target_base, target_end),
        )

    buckets = []
    b_append = buckets.append
    rem = 0
    max_col = 0
    while pos != -1:
        end = eq.find(0, pos)
        if end == -1:
            end = p - 1
        hi = end + 1
        sz = hi - pos
        b_append((pos, hi))
        rem += sz
        if sz > max_col:
            max_col = sz
        pos = eq.find(1, end)

    if max_col > (p >> 2) and p > 512:
        sa = sais_bytes(b_tr, k_alpha)
        return bytes(map(b_prev.__getitem__, sa)), sa.index(target)

    # MSD-raffinering direkte med k_arr (gjenbruk av utpakkede heltall)
    off = init_off
    while buckets and rem > 2048:
        shift = off - bin_len
        k_off = k_arr[shift:] + [0] * min(shift, p)
        ko_get = k_off.__getitem__
        new_buckets = []
        nb_append = new_buckets.append
        new_rem = 0

        for lo, hi in buckets:
            sz = hi - lo
            if sz == 2:
                a = sa[lo]
                c = sa[lo + 1]
                ka = k_off[a]
                kc = k_off[c]
                if ka > kc:
                    sa[lo] = c
                    sa[lo + 1] = a
                elif ka == kc:
                    nb_append((lo, hi))
                    new_rem += 2
            else:
                sub = sa[lo:hi]
                sub.sort(key=ko_get)
                sa[lo:hi] = sub
                if sz > 16:
                    sub_k = list(map(ko_get, sub))
                    it_sub = iter(sub_k)
                    next(it_sub)
                    sub_eq = bytes(map(_eq, sub_k, it_sub))
                    s_pos = sub_eq.find(1)
                    while s_pos != -1:
                        s_end = sub_eq.find(0, s_pos)
                        if s_end == -1:
                            s_end = sz - 1
                        nb_append((lo + s_pos, lo + s_end + 1))
                        new_rem += s_end + 1 - s_pos
                        s_pos = sub_eq.find(1, s_end)
                else:
                    s_lo = 0
                    prev_k = k_off[sub[0]]
                    for j in range(1, sz):
                        cur_k = k_off[sub[j]]
                        if cur_k != prev_k:
                            if j - s_lo > 1:
                                nb_append((lo + s_lo, lo + j))
                                new_rem += j - s_lo
                            s_lo = j
                            prev_k = cur_k
                    if sz - s_lo > 1:
                        nb_append((lo + s_lo, hi))
                        new_rem += sz - s_lo

        if new_rem > (rem * 3) >> 2 or (off >= 25 and new_rem > (p >> 3)):
            sa = sais_bytes(b_tr, k_alpha)
            return bytes(map(b_prev.__getitem__, sa)), sa.index(target)

        buckets = new_buckets
        rem = new_rem
        off += stride

    # Sluttraffinering for <= 2048 elementer med eksponentielt voksende bytes-vinduer
    step = 64
    while buckets:
        if rem * step > (p << 2) and rem > 16:
            sa = sais_bytes(b_tr, k_alpha)
            return bytes(map(b_prev.__getitem__, sa)), sa.index(target)
        new_buckets = []
        nb_append = new_buckets.append
        new_rem = 0

        for lo, hi in buckets:
            if hi - lo == 2:
                a = sa[lo]
                c = sa[lo + 1]
                sa_s = b_tr[a + off : a + off + step]
                sc_s = b_tr[c + off : c + off + step]
                if sa_s > sc_s:
                    sa[lo] = c
                    sa[lo + 1] = a
                elif sa_s == sc_s:
                    nb_append((lo, hi))
                    new_rem += 2
            else:
                sub = sa[lo:hi]
                sub_keys = [b_tr[i + off : i + off + step] for i in sub]
                order = sorted(range(len(sub)), key=sub_keys.__getitem__)
                sa[lo:hi] = [sub[j] for j in order]
                s_lo = 0
                prev_k = sub_keys[order[0]]
                for j in range(1, len(order)):
                    cur_k = sub_keys[order[j]]
                    if cur_k != prev_k:
                        if j - s_lo > 1:
                            nb_append((lo + s_lo, lo + j))
                            new_rem += j - s_lo
                        s_lo = j
                        prev_k = cur_k
                if len(order) - s_lo > 1:
                    nb_append((lo + s_lo, hi))
                    new_rem += len(order) - s_lo

        buckets = new_buckets
        rem = new_rem
        off += step
        step <<= 1

    return (
        bytes(map(b_prev.__getitem__, sa)),
        sa.index(target, target_base, target_end),
    )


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

    bwt_base, primary_p = bwt_lyndon(t_bytes, target, chars)

    if k == 1:
        sys.stdout.buffer.write(bwt_base + f"\n{primary_p}\n".encode("ascii"))
    else:
        if p > 256:
            rep = {c: bytes([c]) * k for c in set(bwt_base)}
            out_bwt = b"".join(map(rep.__getitem__, bwt_base))
        else:
            out_bwt = b"".join(bytes([c]) * k for c in bwt_base)
        sys.stdout.buffer.write(out_bwt + f"\n{primary_p * k}\n".encode("ascii"))


if __name__ == "__main__":
    solve()
