import cmath
import sys
from math import cos, pi, sin, sqrt
from operator import add, mul, sub

def fft_slice(a, invert=False):
    n = len(a)
    j = 0
    for i in range(1, n):
        bit = n >> 1
        while j & bit:
            j ^= bit
            bit >>= 1
        j ^= bit
        if i < j:
            a[i], a[j] = a[j], a[i]

    sign = 2.0 * pi if invert else -2.0 * pi
    length = 2
    while length <= n:
        half = length >> 1
        ang = sign / length
        tw = [complex(cos(ang * k), sin(ang * k)) for k in range(half)]
        if half >= 8:
            for i in range(0, n, length):
                u = a[i:i + half]
                v = list(map(mul, a[i + half:i + length], tw))
                a[i:i + half] = map(add, u, v)
                a[i + half:i + length] = map(sub, u, v)
        else:
            for i in range(0, n, length):
                for k in range(half):
                    u = a[i + k]
                    v = a[i + k + half] * tw[k]
                    a[i + k] = u + v
                    a[i + k + half] = u - v
        length <<= 1

    if invert:
        inv_n = 1.0 / n
        a = [z * inv_n for z in a]
    return a

def rfft_pow2(v):
    # Half-size real-to-complex FFT for even power-of-2 length N
    n = len(v)
    h = n >> 1
    z = [complex(v[2 * i], v[2 * i + 1]) for i in range(h)]
    Z = fft_slice(z, False)
    out = [0j] * (h + 1)
    out[0] = complex(Z[0].real + Z[0].imag, 0.0)
    out[h] = complex(Z[0].real - Z[0].imag, 0.0)
    ang0 = -2.0 * pi / n
    for k in range(1, h):
        zk = Z[k]
        zmc = Z[h - k].conjugate()
        xe = 0.5 * (zk + zmc)
        xo = -0.5j * (zk - zmc)
        w = complex(cos(ang0 * k), sin(ang0 * k))
        out[k] = xe + w * xo
    return out

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    k_top = int(data[1])
    x = list(map(float, data[2:2 + n]))

    # Makhoul permutation
    v = [0.0] * n
    v[:(n + 1) >> 1] = x[0::2]
    odd = x[1::2]
    for m, val in enumerate(odd):
        v[n - 1 - m] = -val

    mags = [0.0] * n
    ang0 = -pi / (2.0 * n)

    if (n & (n - 1)) == 0:
        # Half-size real FFT + conjugate symmetry V[n - r] = conj(V[r])!
        V = rfft_pow2(v)
        h = n >> 1
        mags[n - 1] = abs(V[0].real) * sqrt(0.5)
        for r in range(1, h):
            vr = V[r]
            a1 = ang0 * r
            mags[r - 1] = abs(vr.real * sin(a1) + vr.imag * cos(a1))
            r2 = n - r
            a2 = ang0 * r2
            # V[n - r] = conj(V[r]) -> (vr.real, -vr.imag)
            mags[r2 - 1] = abs(vr.real * sin(a2) - vr.imag * cos(a2))
        vh = V[h]
        ah = ang0 * h
        mags[h - 1] = abs(vh.real * sin(ah) + vh.imag * cos(ah))
    else:
        # Bluestein Chirp-Z with slice-vectorized FFT
        m = 1
        while m < 2 * n - 1:
            m <<= 1
        chirp = [cmath.exp(-1j * pi * ((k * k) % (2 * n)) / n) for k in range(n)]
        a = [0j] * m
        a[:n] = map(mul, v, chirp)
        b = [0j] * m
        b[0] = 1.0 + 0.0j
        for k in range(1, n):
            cc = chirp[k].conjugate()
            b[k] = cc
            b[m - k] = cc
        a = fft_slice(a, False)
        b = fft_slice(b, False)
        a = list(map(mul, a, b))
        a = fft_slice(a, True)
        V0 = a[0] * chirp[0]
        mags[n - 1] = abs(V0.real) * sqrt(0.5)
        for r in range(1, n):
            vr = a[r] * chirp[r]
            ang = ang0 * r
            mags[r - 1] = abs(vr.real * sin(ang) + vr.imag * cos(ang))

    order = sorted(range(n), key=lambda i: (-mags[i], i))
    sys.stdout.write(" ".join(map(str, order[:k_top])) + "\n")

if __name__ == "__main__":
    solve()
