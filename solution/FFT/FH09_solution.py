import decimal
import re
import sys

TBL0 = str.maketrans("ACGT", "0101")
TBL1 = str.maketrans("ACGT", "0011")


def solve_bitpack(n: int, s: str, t: str) -> None:
    s_rev = s[::-1]
    t_rev = t[::-1]
    s0 = int(s_rev.translate(TBL0), 2)
    s1 = int(s_rev.translate(TBL1), 2)
    t0 = int(t_rev.translate(TBL0), 2)
    t1 = int(t_rev.translate(TBL1), 2)

    msb = 1 << (n - 1)
    half = n >> 1
    best_mis = n + 1
    best_d = 0

    for d in range(n):
        x = s0 ^ t0
        if best_mis > half or x.bit_count() < best_mis:
            m = (x | (s1 ^ t1)).bit_count()
            if m < best_mis:
                best_mis = m
                best_d = d
                if m == 0:
                    break
        t0 = (t0 >> 1) | msb if (t0 & 1) else (t0 >> 1)
        t1 = (t1 >> 1) | msb if (t1 & 1) else (t1 >> 1)

    print(n - best_mis, best_d)


def solve_fnt(n: int, s: str, t: str) -> None:
    cnt_s = {c: s.count(c) for c in "ACGT"}
    cnt_t = {c: t.count(c) for c in "ACGT"}
    common = [c for c in "ACGT" if cnt_s[c] and cnt_t[c]]

    if not common:
        print(0, 0)
        return

    mult = 1
    if len(common) == 4:
        pivot = min("ACGT", key=lambda c: cnt_s[c] + cnt_t[c])
        pairs = tuple(pivot + c for c in "ACGT" if c != pivot)
        offset = -(cnt_s[pivot] + cnt_t[pivot])
        max_val = sum(min(cnt_s[c], cnt_t[c]) for c in "ACGT") - offset
    elif (
        len(common) == 2
        and cnt_s[common[0]] + cnt_s[common[1]] == n
        and cnt_t[common[0]] + cnt_t[common[1]] == n
    ):
        c0 = common[0]
        pairs = (c0,)
        mult = 2
        offset = n - cnt_s[c0] - cnt_t[c0]
        max_val = min(cnt_s[c0], cnt_t[c0])
    else:
        pairs = tuple(common)
        offset = 0
        max_val = sum(min(cnt_s[c], cnt_t[c]) for c in common)

    w = len(str(max_val))
    nw = n * w

    ctx = decimal.getcontext()
    ctx.prec = 2 * nw + 2 * w + 32
    ctx.Emax = decimal.MAX_EMAX
    ctx.Emin = decimal.MIN_EMIN

    s_rev = s[::-1]
    z = "0" * w
    o = "0" * (w - 1) + "1"
    Decimal = decimal.Decimal

    total = Decimal(0)
    for pair in pairs:
        tbl = str.maketrans({c: (o if c in pair else z) for c in "ACGT"})
        total += Decimal(s_rev.translate(tbl)) * Decimal(t.translate(tbl))

    q = total.scaleb(-nw).to_integral_value(decimal.ROUND_FLOOR)
    wrapped = total - q.scaleb(nw) + q

    res = str(wrapped).zfill(nw)
    if w == 1:
        max_chunk = max(res)
        best_d = res.index(max_chunk)
    else:
        chunks = re.findall(f".{{{w}}}", res, re.S)
        max_chunk = max(chunks)
        best_d = chunks.index(max_chunk)

    print(mult * int(max_chunk) + offset, best_d)


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return
    n = int(data[0])
    s = data[1]
    t = data[2]
    if s == t:
        print(n, 0)
        return
    if n <= 3500:
        solve_bitpack(n, s, t)
    else:
        solve_fnt(n, s, t)


if __name__ == "__main__":
    solve()
