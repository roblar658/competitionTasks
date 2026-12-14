import sys
from math import cos, pi
import numpy as np

_c1 = 0.5 * cos(pi / 16.0)
_c2 = 0.5 * cos(2.0 * pi / 16.0)
_c3 = 0.5 * cos(3.0 * pi / 16.0)
_c4 = 0.5 * cos(4.0 * pi / 16.0)  # == sqrt(1 / 8)
_c5 = 0.5 * cos(5.0 * pi / 16.0)
_c6 = 0.5 * cos(6.0 * pi / 16.0)
_c7 = 0.5 * cos(7.0 * pi / 16.0)

DCT = np.array(
    (
        (_c4, _c4, _c4, _c4, _c4, _c4, _c4, _c4),
        (_c1, _c3, _c5, _c7, -_c7, -_c5, -_c3, -_c1),
        (_c2, _c6, -_c6, -_c2, -_c2, -_c6, _c6, _c2),
        (_c3, -_c7, -_c1, -_c5, _c5, _c1, _c7, -_c3),
        (_c4, -_c4, -_c4, _c4, _c4, -_c4, -_c4, _c4),
        (_c5, -_c1, _c7, _c3, -_c3, -_c7, _c1, -_c5),
        (_c6, -_c2, _c2, -_c6, -_c6, _c2, -_c2, _c6),
        (_c7, -_c5, _c3, -_c1, _c1, -_c3, _c5, -_c7),
    ),
    dtype=np.float64,
)
DCT_T = np.ascontiguousarray(DCT.T)

ZIGZAG_FLAT = np.array(
    (
        0, 1, 5, 6, 14, 15, 27, 28,
        2, 4, 7, 13, 16, 26, 29, 42,
        3, 8, 12, 17, 25, 30, 41, 43,
        9, 11, 18, 24, 31, 40, 44, 53,
        10, 19, 23, 32, 39, 45, 52, 54,
        20, 22, 33, 38, 46, 51, 55, 60,
        21, 34, 37, 47, 50, 56, 59, 61,
        35, 36, 48, 49, 57, 58, 62, 63,
    ),
    dtype=np.intp,
)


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
    cb = C >> 3

    # Cast én gang; gjenbruk bufferen B som utdata D i pass 2
    B = data[2:].astype(np.float64)
    T = B.reshape(-1, 8) @ DCT_T
    D = B.reshape(rb, 8, C)
    np.matmul(DCT, T.reshape(rb, 8, C), out=D)

    # Fusert kvadrering + sum over rb uten tilbakeskriving til D
    D2d = D.reshape(rb, -1)
    flat = np.einsum("ij,ij->j", D2d, D2d).reshape(8, cb, 8).sum(axis=1).ravel()

    dc = float(flat[0])
    ac_sum = float(flat.sum()) - dc
    flat[0] = -1.0

    idx = np.argpartition(flat, 59)[59:]
    top5 = ZIGZAG_FLAT[idx[np.argsort(flat[idx])[::-1]]].tolist()

    print(f"{round(dc)} {round(ac_sum)}\n{' '.join(map(str, top5))}")


if __name__ == "__main__":
    solve()
