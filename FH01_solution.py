import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, neg, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return

    n = int(data[0])
    x = list(map(int, data[1 : n + 1]))
    half_n = n >> 1

    # Kun k i [1, floor(N/2)] trengs -> M >= N + floor(N/2) er tilstrekkelig
    m = 1 << (n + half_n - 1).bit_length()
    half = m >> 1
    q = m >> 2

    # Chirp-faktorer exp(+i * pi * k^2 / N), halvert ved symmetrien (N - k)^2 = k^2 + N^2 (mod 2N)
    two_n = n << 1
    scale = math.pi / n
    rect = cmath.rect
    chirp_half = [rect(1.0, ((k * k) % two_n) * scale) for k in range(half_n + 1)]
    if n & 1:
        chirp = chirp_half + list(map(neg, chirp_half[half_n:0:-1]))
    else:
        chirp = chirp_half + chirp_half[half_n - 1 : 0 : -1]

    # Twiddle-faktorer W_M^k kun for første kvadrant (M/4), resten via * (-1j)
    ang_step = -2.0 * math.pi / m
    w_q = [rect(1.0, k * ang_step) for k in range(q)]
    w0 = w_q + list(map(mul, w_q, repeat(-1j)))
    w0_conj = list(map(complex.conjugate, w0))

    # Første DIF-trinn for a og b
    u_a = list(map(mul, x, map(complex.conjugate, chirp)))
    a = [0j] * m
    if n <= half:
        a[0 : 2 * n : 2] = u_a
        a[1 : 2 * n : 2] = map(mul, u_a, w0[:n])
    else:
        a[:n] = u_a
        u = a[:half]
        v = a[half:]
        a[0::2] = map(add, u, v)
        a[1::2] = map(mul, map(sub, u, v), w0)

    b = [0j] * m
    b[: half_n + 1] = chirp_half
    b[m - n + 1 :] = chirp[n - 1 : 0 : -1]
    u = b[:half]
    v = b[half:]
    b[0::2] = map(add, u, v)
    b[1::2] = map(mul, map(sub, u, v), w0)

    # Gjenværende DIF-trinn (Pease/Stockham-struktur i C via map og slice)
    step = 2
    while step < half:
        w = list(chain.from_iterable(map(repeat, w0[::step], repeat(step))))
        u = a[:half]
        v = a[half:]
        a[0::2] = map(add, u, v)
        a[1::2] = map(mul, map(sub, u, v), w)

        u = b[:half]
        v = b[half:]
        b[0::2] = map(add, u, v)
        b[1::2] = map(mul, map(sub, u, v), w)
        step <<= 1

    # Siste DIF-trinn (twiddle = 1), punktvis multiplikasjon og første DIT-trinn sammenslått
    ua, va = a[:half], a[half:]
    ub, vb = b[:half], b[half:]
    t0 = list(map(mul, map(add, ua, va), map(add, ub, vb)))
    t1 = list(map(mul, map(sub, ua, va), map(sub, ub, vb)))
    c = list(map(add, t0, t1)) + list(map(sub, t0, t1))

    # Invers DIT-FFT fra bit-reversert tilbake til normal rekkefølge
    step = half >> 1
    while step > 1:
        t0 = c[0::2]
        t1 = list(
            map(
                mul,
                c[1::2],
                chain.from_iterable(map(repeat, w0_conj[::step], repeat(step))),
            )
        )
        c = list(map(add, t0, t1)) + list(map(sub, t0, t1))
        step >>= 1

    # Siste DIT-trinn: beregn kun |c[k]| for k i [1, floor(N/2)] (siden |chirp[k]| == 1)
    end = 2 * half_n + 2
    mags = list(
        map(
            abs,
            map(
                add,
                c[2:end:2],
                map(mul, c[3 : end + 1 : 2], w0_conj[1 : half_n + 1]),
            ),
        )
    )

    best_mag = max(mags)
    best_k = mags.index(best_mag) + 1
    print(f"{best_k} {round(best_mag / m)}")


if __name__ == "__main__":
    main()
