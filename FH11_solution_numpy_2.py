import sys
from math import cos, pi, sqrt
import numpy as np

ZIGZAG_COLS = np.array(
    (
        (0, 2, 3, 9, 10, 20, 21, 35),
        (1, 4, 8, 11, 19, 22, 34, 36),
        (5, 7, 12, 18, 23, 33, 37, 48),
        (6, 13, 17, 24, 32, 38, 47, 49),
        (14, 16, 25, 31, 39, 46, 50, 57),
        (15, 26, 30, 40, 45, 51, 56, 58),
        (27, 29, 41, 44, 52, 55, 59, 62),
        (28, 42, 43, 53, 54, 60, 61, 63),
    ),
    dtype=np.intp,
)

C2 = cos(2.0 * pi / 16.0)
C4 = cos(4.0 * pi / 16.0)
C6 = cos(6.0 * pi / 16.0)
M2 = C2 - C6
M4 = C2 + C6

S2 = np.array(
    (
        0.125,
        1.0 / (16.0 * cos(pi / 16.0) ** 2),
        1.0 / (16.0 * C2 * C2),
        1.0 / (16.0 * cos(3.0 * pi / 16.0) ** 2),
        0.125,
        1.0 / (16.0 * cos(5.0 * pi / 16.0) ** 2),
        1.0 / (16.0 * C6 * C6),
        1.0 / (16.0 * cos(7.0 * pi / 16.0) ** 2),
    ),
    dtype=np.float64,
)

_u = np.arange(8)[:, None]
_r = np.arange(8)[None, :]
_alpha = np.where(_u == 0, sqrt(0.125), 0.5)
DCT_ROW = _alpha * np.cos(pi * (2 * _r + 1) * _u / 16.0)


def solve():
    raw = sys.stdin.buffer.read()
    if not raw:
        return

    data = np.fromstring(raw.decode("ascii"), dtype=np.int32, sep=" ")
    if data.size == 0:
        return

    R = int(data[0])
    C = int(data[1])
    rb = R >> 3
    M = C >> 3
    nb = rb * M

    # Zero-copy visning med akser (r, br, bc, c) slik at r = 0..7 allerede ligger ytterst
    B4 = data[2:].reshape(rb, 8, M, 8).transpose(1, 0, 2, 3)
    x0, x1, x2, x3, x4, x5, x6, x7 = (B4[..., c] for c in range(8))

    # Pass 1: Horisontal AAN 1D DCT-II på alle (8, nb) rader samtidig
    s0 = np.add(x0, x7, dtype=np.float64, order="C").reshape(8, nb)
    s1 = np.add(x1, x6, dtype=np.float64, order="C").reshape(8, nb)
    s2 = np.add(x2, x5, dtype=np.float64, order="C").reshape(8, nb)
    s3 = np.add(x3, x4, dtype=np.float64, order="C").reshape(8, nb)
    d0 = np.subtract(x0, x7, dtype=np.float64, order="C").reshape(8, nb)
    d1 = np.subtract(x1, x6, dtype=np.float64, order="C").reshape(8, nb)
    d2 = np.subtract(x2, x5, dtype=np.float64, order="C").reshape(8, nb)
    d3 = np.subtract(x3, x4, dtype=np.float64, order="C").reshape(8, nb)

    e0 = s0 + s3
    e1 = s1 + s2
    f0 = s0 - s3
    f1 = s1 - s2
    z1 = (f0 + f1) * C4

    a0 = d3 + d2
    a1 = d2 + d1
    a2 = d1 + d0
    z5 = (a0 - a2) * C6
    z2 = a0 * M2 + z5
    z4 = a2 * M4 + z5
    z3 = a1 * C4
    p0 = d0 + z3
    p1 = d0 - z3

    Y = np.empty((8, 8, nb), dtype=np.float64)
    np.add(e0, e1, out=Y[0])
    np.add(p0, z4, out=Y[1])
    np.add(f0, z1, out=Y[2])
    np.subtract(p1, z2, out=Y[3])
    np.subtract(e0, e1, out=Y[4])
    np.add(p1, z2, out=Y[5])
    np.subtract(f0, z1, out=Y[6])
    np.subtract(p0, z4, out=Y[7])

    # Pass 2: Alle 8 stk. 8x8 Gram-matriser i én batchet BLAS-operasjon
    G = Y @ Y.swapaxes(1, 2)
    E_vu = np.sum((DCT_ROW @ G) * DCT_ROW, axis=2) * S2[:, None]

    energy = np.empty(64, dtype=np.float64)
    energy[ZIGZAG_COLS] = E_vu

    ac = energy[1:]
    idx = np.argpartition(ac, -5)[-5:]
    top5 = idx[np.argsort(ac[idx])[::-1]] + 1

    print(f"{round(float(energy[0]))} {round(float(ac.sum()))}\n{' '.join(map(str, top5))}")


if __name__ == "__main__":
    solve()
