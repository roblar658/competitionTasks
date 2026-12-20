import sys
from math import sqrt, sumprod

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    levels = int(data[1])
    a = list(map(float, data[2:2 + n]))

    s7 = sqrt(7.0)
    denom = 16.0 * sqrt(2.0)
    h0 = (1.0 - s7) / denom
    h1 = (5.0 + s7) / denom
    h2 = (14.0 + 2.0 * s7) / denom
    h3 = (14.0 - 2.0 * s7) / denom
    # h4 == h0
    h5 = (-3.0 + s7) / denom
    # g = [h5, -h0, h3, -h2, h1, -h0]
    g0 = h5
    g1 = -h0
    g2 = h3
    g3 = -h2
    g4 = h1

    detail_energies = []
    for _ in range(levels):
        m = len(a)
        ext = a + a[:4] if m >= 4 else a * 3
        s0 = ext[0:m:2]
        s1 = ext[1:m:2]
        s2 = ext[2:m + 2:2]
        s3 = ext[3:m + 2:2]
        s4 = ext[4:m + 4:2]
        s5 = ext[5:m + 4:2]
        next_a = [
            h0 * (v0 + v4) + h1 * v1 + h2 * v2 + h3 * v3 + h5 * v5
            for v0, v1, v2, v3, v4, v5 in zip(s0, s1, s2, s3, s4, s5)
        ]
        d = [
            g0 * v0 + g1 * (v1 + v5) + g2 * v2 + g3 * v3 + g4 * v4
            for v0, v1, v2, v3, v4, v5 in zip(s0, s1, s2, s3, s4, s5)
        ]
        detail_energies.append(sumprod(d, d))
        a = next_a

    ea = sumprod(a, a)
    es = [ea] + detail_energies[::-1]
    sys.stdout.write(" ".join(str(round(e)) for e in es) + "\n")

if __name__ == "__main__":
    solve()
