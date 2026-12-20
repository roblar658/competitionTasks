import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, sub


def stockham_fft(a, w_table):
    n = len(a)
    b = [0j] * n
    half_n = n >> 1
    l = 1
    m = half_n
    while l < n:
        step = m << 1
        if l <= m:
            u = a[:m]
            v = a[m:step]
            b[:m] = map(add, u, v)
            b[half_n : half_n + m] = map(sub, u, v)
            for k in range(1, l):
                base = k * step
                u = a[base : base + m]
                v = list(map(mul, a[base + m : base + step], repeat(w_table[k * m])))
                dst = k * m
                b[dst : dst + m] = map(add, u, v)
                b[dst + half_n : dst + half_n + m] = map(sub, u, v)
        else:
            twiddles = w_table if m == 1 else w_table[::m]
            for j in range(m):
                u = a[j::step]
                v = list(map(mul, a[j + m :: step], twiddles))
                b[j:half_n:m] = map(add, u, v)
                b[half_n + j :: m] = map(sub, u, v)
        a, b = b, a
        l <<= 1
        m >>= 1
    return a


def bit_reverse_int(x: int, bits: int) -> int:
    res = 0
    for _ in range(bits):
        res = (res << 1) | (x & 1)
        x >>= 1
    return res


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    s_cnt = int(data[1])
    scales = list(map(int, data[2 : 2 + s_cnt]))
    x = list(map(float, data[2 + s_cnt : 2 + s_cnt + n]))

    half = n >> 1
    q = n >> 2
    bits = n.bit_length() - 1
    rect = cmath.rect
    ang_step = -2.0 * math.pi / n
    w_q = [rect(1.0, k * ang_step) for k in range(q)]
    w_fwd = w_q + list(map(mul, w_q, repeat(-1j)))
    w_inv = list(map(complex.conjugate, w_fwd))

    # 1. Real FFT of x via half-size N/2 Stockham FFT -> gives exact X[0..N/2]
    z_in = list(map(complex, x[0::2], x[1::2]))
    Z = stockham_fft(z_in, w_fwd[::2])
    X = [0j] * (half + 1)
    z0 = Z[0]
    X[0] = complex(z0.real + z0.imag, 0.0)
    X[half] = complex(z0.real - z0.imag, 0.0)
    for k in range(1, half):
        zk = Z[k]
        znk = Z[half - k].conjugate()
        even = 0.5 * (zk + znk)
        odd = -0.5j * (zk - znk)
        X[k] = even + w_fwd[k] * odd

    # Prebuild Pease DIF twiddle schedules for inverse FFT (+angle)
    pease_w = []
    step = 2
    while step < half:
        pease_w.append(list(chain.from_iterable(map(repeat, w_inv[::step], repeat(step)))))
        step <<= 1

    # 2. For each scale, compute prod[1..half], run Pease DIF (+angle) with stage-1 zero shortcut,
    #    take C map(abs) argmax directly in bit-reversed order, and bit-reverse ONLY best_idx!
    two_pi_over_n = 2.0 * math.pi / n
    _exp = math.exp
    _map = map
    _add = add
    _sub = sub
    _mul = mul
    _abs = abs

    peaks = []
    for sc in scales:
        step_w = sc * two_pi_over_n
        # Gaussian support: |sc * wm - 6| < 10 -> outside exp(-50) < 2e-22
        m_lo = max(1, int((6.0 - 10.0) / step_w))
        m_hi = min(half, int((6.0 + 10.0) / step_w) + 1)

        u = [0j] * half
        for m in range(m_lo, min(m_hi, half - 1) + 1):
            d = m * step_w - 6.0
            u[m] = X[m] * _exp(-0.5 * d * d)

        v0 = 0j
        if m_hi >= half:
            d = half * step_w - 6.0
            v0 = X[half] * _exp(-0.5 * d * d)

        # Stage 1 Pease DIF with v[1:] == 0!
        a = [0j] * n
        a[0::2] = u
        a[1::2] = _map(_mul, u, w_inv)
        a[0] = v0
        a[1] = -v0

        for w in pease_w:
            uu = a[:half]
            vv = a[half:]
            a[0::2] = _map(_add, uu, vv)
            a[1::2] = _map(_mul, _map(_sub, uu, vv), w)

        # Final stage (twiddle = 1) + abs
        uu = a[:half]
        vv = a[half:]
        mags_ev = list(_map(_abs, _map(_add, uu, vv)))
        mags_od = list(_map(_abs, _map(_sub, uu, vv)))
        m0 = max(mags_ev)
        m1 = max(mags_od)
        if m0 >= m1:
            best_br = mags_ev.index(m0) << 1
        else:
            best_br = (mags_od.index(m1) << 1) | 1
        peaks.append(bit_reverse_int(best_br, bits))

    sys.stdout.write(" ".join(map(str, peaks)) + "\n")


if __name__ == "__main__":
    main()
