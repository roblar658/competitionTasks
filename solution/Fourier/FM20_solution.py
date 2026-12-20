import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, sub


def pease_dit(a: list[complex], n: int, w0: list[complex]) -> list[complex]:
    half = n >> 1
    rev = [0]
    b = half
    while b:
        rev += list(map(add, rev, repeat(b)))
        b >>= 1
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
    k = int(data[1])
    x = list(map(float, data[2 : 2 + n]))

    # Makhoul O(N log N) DCT-II via Pease FFT (power of 2) or Bluestein Pease FFT (general N)
    v = x[0::2] + x[1::2][::-1]
    rect = cmath.rect
    pi = math.pi

    if (n & (n - 1)) == 0:
        q = n >> 2
        ang = -2.0 * pi / n
        w_q = [rect(1.0, j * ang) for j in range(q)]
        w0 = w_q + list(map(mul, w_q, repeat(-1j)))
        spec = pease_dit([complex(val) for val in v], n, w0)
        step_ang = -0.5 * pi / n
        mags = [abs((spec[j] * rect(1.0, j * step_ang)).real) for j in range(n)]
    else:
        m = 1 << (2 * n - 2).bit_length()
        half = m >> 1
        q = m >> 2
        two_n = n << 1
        sc = pi / n
        chirp = [rect(1.0, ((j * j) % two_n) * sc) for j in range(n)]
        chirp_conj = list(map(complex.conjugate, chirp))

        ang = -2.0 * pi / m
        w_q = [rect(1.0, j * ang) for j in range(q)]
        w0 = w_q + list(map(mul, w_q, repeat(-1j)))
        w0_conj = list(map(complex.conjugate, w0))

        a = [0j] * m
        a[:n] = map(mul, v, chirp_conj)
        b = [0j] * m
        b[:n] = chirp
        b[m - n + 1 :] = chirp[:0:-1]

        # DIF on a and b
        ua, va = a[:half], a[half:]
        a[0::2] = map(add, ua, va)
        a[1::2] = map(mul, map(sub, ua, va), w0)
        ub, vb = b[:half], b[half:]
        b[0::2] = map(add, ub, vb)
        b[1::2] = map(mul, map(sub, ub, vb), w0)

        step = 2
        while step < half:
            w = list(chain.from_iterable(map(repeat, w0[::step], repeat(step))))
            ua, va = a[:half], a[half:]
            a[0::2] = map(add, ua, va)
            a[1::2] = map(mul, map(sub, ua, va), w)
            ub, vb = b[:half], b[half:]
            b[0::2] = map(add, ub, vb)
            b[1::2] = map(mul, map(sub, ub, vb), w)
            step <<= 1

        ua, va = a[:half], a[half:]
        ub, vb = b[:half], b[half:]
        t0 = list(map(mul, map(add, ua, va), map(add, ub, vb)))
        t1 = list(map(mul, map(sub, ua, va), map(sub, ub, vb)))
        c = list(map(add, t0, t1)) + list(map(sub, t0, t1))

        step = half >> 1
        while step > 1:
            t0 = c[0::2]
            t1 = list(map(mul, c[1::2], chain.from_iterable(map(repeat, w0_conj[::step], repeat(step)))))
            c = list(map(add, t0, t1)) + list(map(sub, t0, t1))
            step >>= 1

        t0 = c[0::2]
        t1 = list(map(mul, c[1::2], w0_conj))
        out_c = (list(map(add, t0, t1)) + list(map(sub, t0, t1)))[:n]
        step_ang = -0.5 * pi / n
        mags = [
            abs((out_c[j] * chirp_conj[j] * rect(1.0, j * step_ang)).real)
            for j in range(n)
        ]

    mags[0] *= math.sqrt(0.5)
    top_k = sorted(range(n), key=mags.__getitem__, reverse=True)[:k]
    sys.stdout.write(" ".join(map(str, top_k)) + "\n")


if __name__ == "__main__":
    main()
