import cmath
import math
import sys
from itertools import repeat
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


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    q_min = int(data[1])
    q_max = int(data[2])
    x = list(map(float, data[3 : 3 + n]))

    half = n >> 1
    q = n >> 2
    rect = cmath.rect
    ang_step = -2.0 * math.pi / n
    w_q = [rect(1.0, k * ang_step) for k in range(q)]
    w_fwd = w_q + list(map(mul, w_q, repeat(-1j)))
    w_half = w_fwd[::2]

    # 1. Half-size (N/2) real FFT of x -> compute L[0..half]
    z_in = list(map(complex, x[0::2], x[1::2]))
    Z = stockham_fft(z_in, w_half)

    _log = math.log
    L = [0.0] * (half + 1)
    z0 = Z[0]
    a0 = z0.real + z0.imag
    ah = z0.real - z0.imag
    L[0] = _log(a0 * a0 + 1.0)
    L[half] = _log(ah * ah + 1.0)
    for k in range(1, half):
        zk = Z[k]
        znk = Z[half - k].conjugate()
        xk = 0.5 * (zk + znk) - 0.5j * w_fwd[k] * (zk - znk)
        L[k] = _log(xk.real * xk.real + xk.imag * xk.imag + 1.0)

    # 2. Half-size (N/2) real IFFT of real even L[0..half]
    #    For real X_k (here L[k] = L[N-k] real), pack into length-half complex IFFT:
    #    W[k] = (L[k] + L[half-k]) + (L[k] - L[half-k]) * (i * w_inv[k])
    #    Wait: with w_fwd[k] = cos - i sin, w_inv[k] = cos + i sin, i*w_inv[k] = -sin + i cos = complex(w_fwd.imag, w_fwd.real)
    W = [
        (a + b) + (a - b) * complex(w.imag, w.real)
        for a, b, w in zip(L[:half], L[half:0:-1], w_fwd)
    ]
    w_inv_half = [v.conjugate() for v in w_half]
    c_packed = stockham_fft(W, w_inv_half)

    # c_packed[k].real is unscaled cep[2k], c_packed[k].imag is unscaled cep[2k+1]
    best_q = q_min
    best_v = -1e300
    for q_idx in range(q_min, q_max + 1):
        z = c_packed[q_idx >> 1]
        v = z.imag if (q_idx & 1) else z.real
        if v > best_v:
            best_v = v
            best_q = q_idx
    print(best_q)


if __name__ == "__main__":
    main()
