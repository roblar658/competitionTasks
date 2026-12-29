import sys
from cmath import exp
from math import pi, sin
from operator import mul


def _fft_pow2(a, n):
    # Iterative in-place Cooley-Tukey radix-2 FFT
    j = 0
    for i in range(1, n):
        bit = n >> 1
        while j & bit:
            j ^= bit
            bit >>= 1
        j ^= bit
        if i < j:
            a[i], a[j] = a[j], a[i]
    length = 2
    while length <= n:
        half = length >> 1
        wlen = exp(2j * pi / length)
        for i in range(0, n, length):
            w = 1.0 + 0j
            for k in range(i, i + half):
                u = a[k]
                v = a[k + half] * w
                a[k] = u + v
                a[k + half] = u - v
                w *= wlen
        length <<= 1
    return a


def _dft_mixed(a, n):
    if n == 1:
        return a
    if (n & (n - 1)) == 0:
        return _fft_pow2(a[:], n)
    if (n & 1) == 0:
        h = n >> 1
        even = _dft_mixed(a[0::2], h)
        odd = _dft_mixed(a[1::2], h)
        step = exp(2j * pi / n)
        w = 1.0 + 0j
        res = [0j] * n
        for k in range(h):
            t = w * odd[k]
            e = even[k]
            res[k] = e + t
            res[k + h] = e - t
            w *= step
        return res
    if n % 3 == 0:
        t3 = n // 3
        a0 = _dft_mixed(a[0::3], t3)
        a1 = _dft_mixed(a[1::3], t3)
        a2 = _dft_mixed(a[2::3], t3)
        w3_1 = -0.5 + 0.8660254037844386j
        w3_2 = -0.5 - 0.8660254037844386j
        step = exp(2j * pi / n)
        w = 1.0 + 0j
        res = [0j] * n
        for k in range(t3):
            x0 = a0[k]
            x1 = w * a1[k]
            x2 = (w * w) * a2[k]
            res[k] = x0 + x1 + x2
            res[k + t3] = x0 + x1 * w3_1 + x2 * w3_2
            res[k + 2 * t3] = x0 + x1 * w3_2 + x2 * w3_1
            w *= step
        return res
    if n % 5 == 0:
        t5 = n // 5
        sub = [_dft_mixed(a[r::5], t5) for r in range(5)]
        w5 = [exp(2j * pi * r / 5.0) for r in range(5)]
        step = exp(2j * pi / n)
        w = 1.0 + 0j
        res = [0j] * n
        for k in range(t5):
            w2 = w * w
            w3 = w2 * w
            w4 = w2 * w2
            y0 = sub[0][k]
            y1 = w * sub[1][k]
            y2 = w2 * sub[2][k]
            y3 = w3 * sub[3][k]
            y4 = w4 * sub[4][k]
            res[k] = y0 + y1 + y2 + y3 + y4
            res[k + t5] = y0 + y1 * w5[1] + y2 * w5[2] + y3 * w5[3] + y4 * w5[4]
            res[k + 2 * t5] = y0 + y1 * w5[2] + y2 * w5[4] + y3 * w5[1] + y4 * w5[3]
            res[k + 3 * t5] = y0 + y1 * w5[3] + y2 * w5[1] + y3 * w5[4] + y4 * w5[2]
            res[k + 4 * t5] = y0 + y1 * w5[4] + y2 * w5[3] + y3 * w5[2] + y4 * w5[1]
            w *= step
        return res
    w_tab = [exp(2j * pi * t / n) for t in range(n)]
    return [
        sum(map(mul, a, (w_tab[(j * k) % n] for j in range(n)))) for k in range(n)
    ]


def main():
    data = list(map(int, sys.stdin.buffer.read().split()))
    k_blocks = data[0]
    m = data[1]
    x = data[2:]

    h = m >> 1
    pm = pi / m

    # Exact TDAC aliasing SSE via strided C-level slices per symmetric pair (j, M-1-j)
    sse = 0.0
    for j in range(h):
        s1 = x[j::m]
        s2 = x[m - 1 - j :: m]
        w2 = sin(pm * (j + 0.5)) ** 2
        sse += w2 * (sum(map(mul, s1, s1)) + sum(map(mul, s2, s2)))
    sse *= 0.5

    # Half-size mixed-radix (2/3/5) FFT reduction of length-M DCT-IV for middle frame
    base = ((k_blocks >> 1) - 1) * m
    xf = x[base : base + (m << 1)]
    p2m = pi / (m << 1)
    w = [sin(p2m * (n + 0.5)) for n in range(m)]

    u = [0.0] * m
    mh = m + h
    for r in range(h):
        u[r] = -(w[h - 1 - r] * xf[mh + r] + w[h + r] * xf[mh - 1 - r])
        u[h + r] = w[r] * xf[r] - w[m - 1 - r] * xf[m - 1 - r]

    a = [
        (u[j << 1] - 1j * u[m - 1 - (j << 1)]) * exp(1j * pm * (j + 0.25))
        for j in range(h)
    ]
    b_fft = _dft_mixed(a, h)

    out_x = [0] * m
    post_step = exp(1j * pm)
    pw = 1.0 + 0j
    for idx in range(h):
        z = b_fft[idx] * pw
        out_x[idx << 1] = round(z.real)
        out_x[m - 1 - (idx << 1)] = round(z.imag)
        pw *= post_step

    sys.stdout.write(f"{round(sse)} 0\n{' '.join(map(str, out_x))}\n")


if __name__ == "__main__":
    main()
