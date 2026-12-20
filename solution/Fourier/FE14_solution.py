import sys
from itertools import chain, repeat
from math import cos, pi, sin
from operator import add, mul, sub

def prepare_pease(m):
    rev = [0]
    bit = m >> 1
    while bit:
        rev += list(map(bit.__add__, rev))
        bit >>= 1
    half = m >> 1
    ang = -2.0 * pi / m
    w_base = [complex(cos(ang * j), sin(ang * j)) for j in range(half)]
    stages = []
    step = half >> 1
    while step > 1:
        stages.append(list(chain.from_iterable(map(repeat, w_base[::step], repeat(step)))))
        step >>= 1
    if half >= 2:
        stages.append(w_base)
    return rev, stages

def pease_fft(x, rev, stages):
    a = list(map(x.__getitem__, rev))
    u = a[0::2]
    v = a[1::2]
    a = list(map(add, u, v)) + list(map(sub, u, v))
    for ws in stages:
        u = a[0::2]
        v = list(map(mul, a[1::2], ws))
        a = list(map(add, u, v)) + list(map(sub, u, v))
    return a

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    x = list(map(float, data[1:]))
    mean = sum(x) / n
    x = [v - mean for v in x]
    half = n >> 1
    if n & (n - 1) == 0:
        # Pack N reals into N/2 complex values
        z = [complex(x[2 * j], x[2 * j + 1]) for j in range(half)]
        if half == 1:
            sys.stdout.write("1\n")
            return
        rev, stages = prepare_pease(half)
        Z = pease_fft(z, rev, stages)
        ang = -2.0 * pi / n
        best_k = half
        nyq = 2.0 * (Z[0].real - Z[0].imag)
        best_p = nyq * nyq
        for k in range(1, half):
            zk = Z[k]
            zmk = Z[half - k].conjugate()
            wk = complex(cos(ang * k), sin(ang * k))
            val = (zk + zmk) - 1j * wk * (zk - zmk)
            p = val.real * val.real + val.imag * val.imag
            if p > best_p:
                best_p = p
                best_k = k
        sys.stdout.write(f"{best_k}\n")
        return

    # Non-power-of-two: Bluestein Chirp-Z using Pease FFT
    m = 1 << (2 * n - 2).bit_length()
    rev, stages = prepare_pease(m)
    ang = -pi / n
    two_n = 2 * n
    chirp = [complex(cos(ang * ((j * j) % two_n)), sin(ang * ((j * j) % two_n))) for j in range(n)]
    a = [0j] * m
    a[:n] = map(mul, x, chirp)
    b = [0j] * m
    b[0] = 1.0 + 0.0j
    for j in range(1, n):
        cj = chirp[j].conjugate()
        b[j] = cj
        b[m - j] = cj
    fa = pease_fft(a, rev, stages)
    fb = pease_fft(b, rev, stages)
    ab_conj = [(u * v).conjugate() for u, v in zip(fa, fb)]
    c = pease_fft(ab_conj, rev, stages)
    mags = list(map(abs, c[1:half + 1]))
    best_k = mags.index(max(mags)) + 1
    sys.stdout.write(f"{best_k}\n")

if __name__ == "__main__":
    main()
