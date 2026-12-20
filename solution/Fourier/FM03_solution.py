import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    x = list(map(float, data[1 : 1 + n]))

    # Half-size RFFT (M = N / 2) + frequency-domain Hann convolution:
    # Y[k] = 0.5*X[k] - 0.25*(X[k-1] + X[k+1]) -> scale by 4 since PSLR is a ratio
    m = n >> 1
    half = m >> 1
    rect = cmath.rect

    # Pack z[j] = x[2j] + i*x[2j+1] in bit-reversed order of length m
    rev = [0]
    b = half
    while b:
        rev += list(map(add, rev, repeat(b)))
        b >>= 1
    z = list(map(complex, x[0::2], x[1::2]))
    z = list(map(z.__getitem__, rev))

    # Twiddles of length m for Pease DIT FFT (also gives W_N^k for unpack!)
    ang_n = -2.0 * math.pi / n
    q_n = n >> 2  # = m // 2 = half
    w_q = [rect(1.0, k * ang_n) for k in range(q_n)]
    w_n = w_q + list(map(mul, w_q, repeat(-1j)))  # W_N^0 .. W_N^{m-1}
    w0 = w_n[0::2]  # W_M^0 .. W_M^{half-1}

    # Pease DIT FFT of length m
    t0 = z[0::2]
    t1 = z[1::2]
    z = list(map(add, t0, t1)) + list(map(sub, t0, t1))

    step = half >> 1
    while step > 1:
        tw = chain.from_iterable(map(repeat, w0[::step], repeat(step)))
        t0 = z[0::2]
        t1 = list(map(mul, z[1::2], tw))
        z = list(map(add, t0, t1)) + list(map(sub, t0, t1))
        step >>= 1

    if half > 1:
        t0 = z[0::2]
        t1 = list(map(mul, z[1::2], w0))
        z = list(map(add, t0, t1)) + list(map(sub, t0, t1))

    # Unpack 2*X[0..m] from Z[0..m-1]
    z0 = z[0]
    x0 = 2.0 * (z0.real + z0.imag) + 0j
    xm = 2.0 * (z0.real - z0.imag) + 0j
    zf = z[1:]
    zr = list(map(complex.conjugate, z[:0:-1]))
    # 2*X[k] = (Z[k] + conj(Z[m-k])) + (-1j * W_N^k) * (Z[k] - conj(Z[m-k]))
    # Notice -1j * W_N^k for k=1..m-1
    tw_u = list(map(mul, w_n[1:], repeat(-1j)))
    x_mid = list(map(add, map(add, zf, zr), map(mul, map(sub, zf, zr), tw_u)))
    # X2 = [2*X[0], 2*X[1], ..., 2*X[m], 2*conj(X[m-1])]
    x2 = [x0] + x_mid + [xm, x_mid[-1].conjugate()]

    # 4*Y[k] = 2*(2*X[k]) - (2*X[k-1] + 2*X[k+1]) for k = 1..m
    c_mid = x2[1 : m + 1]
    c_prev = x2[0:m]
    c_next = x2[2 : m + 2]
    mags = list(map(abs, map(sub, map(add, c_mid, c_mid), map(add, c_prev, c_next))))

    peak = max(mags)
    k_star = mags.index(peak) + 1
    s_max = 0.0
    if k_star > 3:
        s_max = max(mags[: k_star - 3])
    if k_star + 2 < m:
        s2 = max(mags[k_star + 2 :])
        if s2 > s_max:
            s_max = s2

    sys.stdout.write(f"{k_star} {round(100.0 * peak / s_max)}\n")


if __name__ == "__main__":
    main()
