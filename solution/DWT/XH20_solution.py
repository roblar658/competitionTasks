from itertools import repeat
from operator import add, mul, rshift, sub
import sys

ALPHA = -103949
BETA = -3472
GAMMA = 57862
DELTA = 29066


def solve() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return

    mode = tokens[0]
    n = int(tokens[1])
    levels = int(tokens[2])
    a = list(map(int, tokens[3 : 3 + n]))

    r_alpha = repeat(ALPHA)
    r_beta = repeat(BETA)
    r_gamma = repeat(GAMMA)
    r_delta = repeat(DELTA)
    r_half = repeat(32768)
    r_16 = repeat(16)

    if mode == b"FWD":
        # No-copy multi-level stack using pure C-backed map pipelines
        s = a
        details = []
        for _ in range(levels):
            d = s[1::2]
            s = s[0::2]

            s_r = s[1:]
            s_r.append(s[-1])
            d = list(map(add, d, map(rshift, map(add, map(mul, map(add, s, s_r), r_alpha), r_half), r_16)))

            d_l = [d[0], *d[:-1]]
            s = list(map(add, s, map(rshift, map(add, map(mul, map(add, d_l, d), r_beta), r_half), r_16)))

            s_r = s[1:]
            s_r.append(s[-1])
            d = list(map(add, d, map(rshift, map(add, map(mul, map(add, s, s_r), r_gamma), r_half), r_16)))

            d_l = [d[0], *d[:-1]]
            s = list(map(add, s, map(rshift, map(add, map(mul, map(add, d_l, d), r_delta), r_half), r_16)))

            details.append(d)

        out = s
        for d in reversed(details):
            out.extend(d)
    else:
        base_m = n >> levels
        s = a[:base_m]
        offset = base_m
        for _ in range(levels):
            d = a[offset : offset + base_m]
            offset += base_m

            d_l = [d[0], *d[:-1]]
            s = list(map(sub, s, map(rshift, map(add, map(mul, map(add, d_l, d), r_delta), r_half), r_16)))

            s_r = s[1:]
            s_r.append(s[-1])
            d = list(map(sub, d, map(rshift, map(add, map(mul, map(add, s, s_r), r_gamma), r_half), r_16)))

            d_l = [d[0], *d[:-1]]
            s = list(map(sub, s, map(rshift, map(add, map(mul, map(add, d_l, d), r_beta), r_half), r_16)))

            s_r = s[1:]
            s_r.append(s[-1])
            d = list(map(sub, d, map(rshift, map(add, map(mul, map(add, s, s_r), r_alpha), r_half), r_16)))

            base_m <<= 1
            rec = [0] * base_m
            rec[0::2] = s
            rec[1::2] = d
            s = rec
        out = s

    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    solve()
