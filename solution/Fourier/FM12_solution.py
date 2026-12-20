import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, sub


def pease_dit(a: list[complex], rev: list[int], w0: list[complex], half: int) -> list[complex]:
    a = list(map(a.__getitem__, rev))
    t0 = a[0::2]
    t1 = a[1::2]
    a = list(map(add, t0, t1)) + list(map(sub, t0, t1))
    step = half >> 1
    while step > 1:
        tw = chain.from_iterable(map(repeat, w0[::step], repeat(step)))
        t0 = a[0::2]
        t1 = list(map(mul, a[1::2], tw))
        a = list(map(add, t0, t1)) + list(map(sub, t0, t1))
        step >>= 1
    if half > 1:
        t0 = a[0::2]
        t1 = list(map(mul, a[1::2], w0))
        a = list(map(add, t0, t1)) + list(map(sub, t0, t1))
    return a


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    k_lo = int(data[1])
    k_hi = int(data[2])
    x = list(map(float, data[3 : 3 + n]))

    # Half-size RFFT (M = N / 2) + bandpass mask + Half-size IRFFT
    m = n >> 1
    half = m >> 1
    rect = cmath.rect

    rev = [0]
    b = half
    while b:
        rev += list(map(add, rev, repeat(b)))
        b >>= 1

    ang_n = -2.0 * math.pi / n
    w_q = [rect(1.0, k * ang_n) for k in range(half)]
    w_n = w_q + list(map(mul, w_q, repeat(-1j)))
    w0 = w_n[0::2]
    w0_conj = list(map(complex.conjugate, w0))

    z = list(map(complex, x[0::2], x[1::2]))
    z = pease_dit(z, rev, w0, half)

    # Unpack 2*X[0..m]
    z0 = z[0]
    x2 = [0j] * (m + 1)
    # Note: k_lo >= 1 so x2[0] is always 0 after bandpass!
    if k_hi == m:
        x2[m] = 2.0 * (z0.real - z0.imag) + 0j

    lo_mid = max(1, k_lo)
    hi_mid = min(m - 1, k_hi)
    if lo_mid <= hi_mid:
        zf = z[lo_mid : hi_mid + 1]
        zr = list(map(complex.conjugate, z[m - lo_mid : m - hi_mid - 1 : -1]))
        tw_u = list(map(mul, w_n[lo_mid : hi_mid + 1], repeat(-1j)))
        x2[lo_mid : hi_mid + 1] = map(add, map(add, zf, zr), map(mul, map(sub, zf, zr), tw_u))

    # Pack 4*Z_back[0..m-1] for inverse M-pt FFT
    xf = x2[:m]
    xr = list(map(complex.conjugate, x2[m:0:-1]))
    tw_inv = list(map(mul, map(complex.conjugate, w_n), repeat(1j)))
    z_back = list(map(add, map(add, xf, xr), map(mul, map(sub, xf, xr), tw_inv)))

    # Inverse M-pt FFT (unnormalized -> result is 4*M * (y[2j] + i*y[2j+1]) = 2*N * ...)
    z_out = pease_dit(z_back, rev, w0_conj, half)
    scale = 0.5 / n
    out = [0] * n
    out[0::2] = [round(c.real * scale) for c in z_out]
    out[1::2] = [round(c.imag * scale) for c in z_out]
    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    main()
