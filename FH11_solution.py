import sys
from itertools import repeat
from math import cos, pi, sqrt
from operator import add, mul, sub

try:
    from math import sumprod
except ImportError:
    def sumprod(a, b):
        return sum(map(mul, a, b))

ZIGZAG_COLS = (
    (0, 2, 3, 9, 10, 20, 21, 35),
    (1, 4, 8, 11, 19, 22, 34, 36),
    (5, 7, 12, 18, 23, 33, 37, 48),
    (6, 13, 17, 24, 32, 38, 47, 49),
    (14, 16, 25, 31, 39, 46, 50, 57),
    (15, 26, 30, 40, 45, 51, 56, 58),
    (27, 29, 41, 44, 52, 55, 59, 62),
    (28, 42, 43, 53, 54, 60, 61, 63),
)


def solve():
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return

    R, C = data[0], data[1]

    # Pass 1: Horisontal AAN 1D DCT på alle (R * C / 8) rader samtidig i C
    x0 = data[2::8]
    x1 = data[3::8]
    x2 = data[4::8]
    x3 = data[5::8]
    x4 = data[6::8]
    x5 = data[7::8]
    x6 = data[8::8]
    x7 = data[9::8]

    C2 = cos(2.0 * pi / 16.0)
    C4 = cos(4.0 * pi / 16.0)
    C6 = cos(6.0 * pi / 16.0)
    M2 = C2 - C6
    M4 = C2 + C6

    s0 = list(map(add, x0, x7))
    s1 = list(map(add, x1, x6))
    s2 = list(map(add, x2, x5))
    s3 = list(map(add, x3, x4))
    d0 = list(map(sub, x0, x7))
    d1 = list(map(sub, x1, x6))
    d2 = list(map(sub, x2, x5))
    d3 = map(sub, x3, x4)

    e0 = list(map(add, s0, s3))
    e1 = list(map(add, s1, s2))
    f0 = list(map(sub, s0, s3))
    f1 = map(sub, s1, s2)
    z1 = list(map(mul, map(add, f0, f1), repeat(C4)))

    a0 = list(map(add, d3, d2))
    a1 = map(add, d2, d1)
    a2 = list(map(add, d1, d0))
    z5 = list(map(mul, map(sub, a0, a2), repeat(C6)))
    z2 = list(map(add, map(mul, a0, repeat(M2)), z5))
    z4 = list(map(add, map(mul, a2, repeat(M4)), z5))
    z3 = list(map(mul, a1, repeat(C4)))
    p0 = list(map(add, d0, z3))
    p1 = list(map(sub, d0, z3))

    ts = (
        list(map(add, e0, e1)),
        list(map(add, p0, z4)),
        list(map(add, f0, z1)),
        list(map(sub, p1, z2)),
        list(map(sub, e0, e1)),
        list(map(add, p1, z2)),
        list(map(sub, f0, z1)),
        list(map(sub, p0, z4)),
    )

    S2 = (
        0.125,
        1.0 / (16.0 * cos(pi / 16.0) ** 2),
        1.0 / (16.0 * C2 * C2),
        1.0 / (16.0 * cos(3.0 * pi / 16.0) ** 2),
        0.125,
        1.0 / (16.0 * cos(5.0 * pi / 16.0) ** 2),
        1.0 / (16.0 * C6 * C6),
        1.0 / (16.0 * cos(7.0 * pi / 16.0) ** 2),
    )

    # Kvadratiske vekter for øvre trekant av 8x8 Gram-matrisen (36 elementer per u)
    W = []
    for u in range(8):
        alpha = sqrt(0.125) if u == 0 else 0.5
        cu = [alpha * cos(pi * (2 * r + 1) * u / 16.0) for r in range(8)]
        W.append([
            cu[r] * cu[r] if r == r2 else 2.0 * cu[r] * cu[r2]
            for r in range(8)
            for r2 in range(r, 8)
        ])

    # Pass 2: 8x8 Gram-matrise per kolonnefrekvens v via C-level sumprod
    M = C >> 3
    total = R * M
    step = M << 3
    energy = [0.0] * 64

    for tv, sv, zz_col in zip(ts, S2, ZIGZAG_COLS):
        if R == 8:
            y = [tv[r * M : (r + 1) * M] for r in range(8)]
        elif M == 1:
            y = [tv[r::8] for r in range(8)]
        else:
            y = []
            for r in range(8):
                yr = []
                ext = yr.extend
                for i in range(r * M, total, step):
                    ext(tv[i : i + M])
                y.append(yr)

        g = [sumprod(y[r], y[r2]) for r in range(8) for r2 in range(r, 8)]
        for wu, z in zip(W, zz_col):
            energy[z] = sumprod(wu, g) * sv

    top5 = sorted(range(1, 64), key=energy.__getitem__, reverse=True)[:5]
    print(f"{round(energy[0])} {round(sum(energy[1:]))}\n{' '.join(map(str, top5))}")


if __name__ == "__main__":
    solve()
