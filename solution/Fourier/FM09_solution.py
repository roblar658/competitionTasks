import cmath
import math
import sys
from itertools import repeat
from operator import add, mul, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    w = int(data[1])
    h = int(data[2])
    x = list(map(float, data[3 : 3 + n]))

    num_frames = (n - w) // h + 1
    m = w >> 1
    half = m >> 1
    rect = cmath.rect

    # Build M lists of length num_frames via C strided slices:
    # z[j][f] = x[f*h + 2*j] + 1j * x[f*h + 2*j + 1]
    last_base = (num_frames - 1) * h
    z = [
        list(
            map(
                complex,
                x[2 * j : last_base + 2 * j + 1 : h],
                x[2 * j + 1 : last_base + 2 * j + 2 : h],
            )
        )
        for j in range(m)
    ]

    # Bit-reversal of the M frame-vectors (only M <= 128 references!)
    rev = [0]
    b = half
    while b:
        rev += list(map(add, rev, repeat(b)))
        b >>= 1
    z = [z[r] for r in rev]

    ang_w = -2.0 * math.pi / w
    w_full = [rect(1.0, k * ang_w) for k in range(m)]

    # Cooley-Tukey DIT FFT across ALL frames vectorized in C
    length = 2
    while length <= m:
        hl = length >> 1
        step_w = m // length  # index stride in w_full (using w_full[2*...])
        for start in range(0, m, length):
            for k in range(hl):
                u = z[start + k]
                v = z[start + k + hl]
                if k == 0:
                    z[start + k] = list(map(add, u, v))
                    z[start + k + hl] = list(map(sub, u, v))
                else:
                    tw = w_full[2 * k * step_w]
                    t = list(map(mul, v, repeat(tw)))
                    z[start + k] = list(map(add, u, t))
                    z[start + k + hl] = list(map(sub, u, t))
        length <<= 1

    # Unpack 2*X[0..m] across all frames, plus 2*conj(X[m-1]) at index m+1
    z0 = z[0]
    x2 = [None] * (m + 2)
    x2[0] = [2.0 * (v.real + v.imag) + 0j for v in z0]
    x2[m] = [2.0 * (v.real - v.imag) + 0j for v in z0]
    for k in range(1, m):
        zf = z[k]
        zr = list(map(complex.conjugate, z[m - k]))
        tw = -1j * w_full[k]
        x2[k] = list(map(add, map(add, zf, zr), map(mul, map(sub, zf, zr), repeat(tw))))
    x2[m + 1] = list(map(complex.conjugate, x2[m - 1]))

    # Frequency-domain Hann: 4*Y[k] = 2*(2*X[k]) - (2*X[k-1] + 2*X[k+1]) for k = 1..m
    best_mag = [-1.0] * num_frames
    best_bin = [1] * num_frames
    for k in range(1, m + 1):
        ck = x2[k]
        mags = list(map(abs, map(sub, map(add, ck, ck), map(add, x2[k - 1], x2[k + 1]))))
        for f in range(num_frames):
            mv = mags[f]
            if mv > best_mag[f]:
                best_mag[f] = mv
                best_bin[f] = k

    sys.stdout.write(" ".join(map(str, best_bin)) + "\n")


if __name__ == "__main__":
    main()
