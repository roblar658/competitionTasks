import sys
from itertools import repeat
from math import sumprod
from operator import add, mul, rshift, sub, truediv

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    levels = int(data[1])
    delta = int(data[2])
    orig = list(map(int, data[3:3 + n]))

    r1 = repeat(1)
    r2 = repeat(2)

    s = orig
    details = []
    lens = []
    nonzero = 0
    rd = repeat(delta)

    for _ in range(levels):
        m = len(s)
        lens.append(m)
        o = m >> 1
        ev = s[0::2]
        od = s[1::2]

        s_r = ev[1:] if (m & 1) else ev[1:] + [ev[-1]]
        d = list(map(sub, od, map(rshift, map(add, ev, s_r), r1)))

        if m & 1:
            d_l = [d[0]] + d
            d_r = d + [d[-1]]
        else:
            d_l = [d[0]] + d[:-1]
            d_r = d
        s = list(map(add, ev, map(rshift, map(add, map(add, d_l, d_r), r2), r2)))

        if delta == 1:
            nonzero += o - d.count(0)
        else:
            # C-pipeline dead-zone quantization via int(c / delta) * delta (IEEE-754 exact for |c| < 2^53)
            q = list(map(int, map(truediv, d, rd)))
            nonzero += o - q.count(0)
            d = list(map(mul, q, rd))
        details.append(d)

    if delta == 1:
        sys.stdout.write(f"{nonzero} 0\n")
        return

    for lvl in range(levels - 1, -1, -1):
        m = lens[lvl]
        d = details[lvl]
        if m & 1:
            d_l = [d[0]] + d
            d_r = d + [d[-1]]
        else:
            d_l = [d[0]] + d[:-1]
            d_r = d
        ev = list(map(sub, s, map(rshift, map(add, map(add, d_l, d_r), r2), r2)))

        s_r = ev[1:] if (m & 1) else ev[1:] + [ev[-1]]
        od = list(map(add, d, map(rshift, map(add, ev, s_r), r1)))

        rec = [0] * m
        rec[0::2] = ev
        rec[1::2] = od
        s = rec

    diff = list(map(sub, orig, s))
    sse = sumprod(diff, diff)
    sys.stdout.write(f"{nonzero} {sse}\n")

if __name__ == "__main__":
    solve()
