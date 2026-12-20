import cmath
import math
import sys
from itertools import chain, repeat
from operator import add, mul, neg, sub


def pease_r4_convolve_half(a, b, m, out_len):
    """Radix-4 + Radix-2 Pease DIF/DIT convolution returning |c[1..out_len]|."""
    half = m >> 1
    q = m >> 2
    rect = cmath.rect
    ang_step = -2.0 * math.pi / m
    w_q = [rect(1.0, k * ang_step) for k in range(q)]
    w1 = w_q + list(map(mul, w_q, repeat(-1j)))
    w1_conj = list(map(complex.conjugate, w1))

    # Forward DIF: radix-4 stages while step * 4 <= half
    r4_steps = []
    step = 1
    while step * 4 <= half:
        r4_steps.append(step)
        if step == 1:
            tw1 = w1[:q]
            tw2 = w1[::2]
            tw3 = list(map(mul, tw1, tw2))
        else:
            tw1 = list(chain.from_iterable(map(repeat, w1[:q:step], repeat(step))))
            tw2 = list(chain.from_iterable(map(repeat, w1[:: step << 1], repeat(step))))
            tw3 = list(map(mul, tw1, tw2))

        for arr in (a, b):
            x0 = arr[0:q]
            x1 = arr[q:half]
            x2 = arr[half : half + q]
            x3 = arr[half + q : m]

            t0 = list(map(add, x0, x2))
            t1 = list(map(sub, x0, x2))
            t2 = list(map(add, x1, x3))
            t3 = list(map(mul, map(sub, x1, x3), repeat(-1j)))

            arr[0::4] = map(add, t0, t2)
            arr[1::4] = map(mul, map(add, t1, t3), tw1)
            arr[2::4] = map(mul, map(sub, t0, t2), tw2)
            arr[3::4] = map(mul, map(sub, t1, t3), tw3)

        step <<= 2

    did_mid_r2 = step < half
    if did_mid_r2:
        w = list(chain.from_iterable(map(repeat, w1[::step], repeat(step))))
        for arr in (a, b):
            u = arr[:half]
            v = arr[half:]
            arr[0::2] = map(add, u, v)
            arr[1::2] = map(mul, map(sub, u, v), w)

    # Fused last radix-2 DIF + pointwise multiply + first radix-2 DIT
    ua, va = a[:half], a[half:]
    ub, vb = b[:half], b[half:]
    t0 = list(map(mul, map(add, ua, va), map(add, ub, vb)))
    t1 = list(map(mul, map(sub, ua, va), map(sub, ub, vb)))
    c = list(map(add, t0, t1)) + list(map(sub, t0, t1))

    # Undo mid radix-2 stage in exact reverse order
    if did_mid_r2:
        w = list(chain.from_iterable(map(repeat, w1_conj[::step], repeat(step))))
        t0 = c[0::2]
        t1 = list(map(mul, c[1::2], w))
        c = list(map(add, t0, t1)) + list(map(sub, t0, t1))

    # Undo radix-4 stages in exact reverse order
    for s in reversed(r4_steps):
        if s == 1:
            tw1 = w1_conj[:q]
            tw2 = w1_conj[::2]
            tw3 = list(map(mul, tw1, tw2))
        else:
            tw1 = list(chain.from_iterable(map(repeat, w1_conj[:q:s], repeat(s))))
            tw2 = list(chain.from_iterable(map(repeat, w1_conj[:: s << 1], repeat(s))))
            tw3 = list(map(mul, tw1, tw2))

        y0 = c[0::4]
        y1 = list(map(mul, c[1::4], tw1))
        y2 = list(map(mul, c[2::4], tw2))
        y3 = list(map(mul, c[3::4], tw3))

        p0 = list(map(add, y0, y2))
        p1 = list(map(sub, y0, y2))
        p2 = list(map(add, y1, y3))
        p3 = list(map(mul, map(sub, y1, y3), repeat(1j)))

        if s == 1:
            # Only need c[1..out_len], all within first half [0..half-1]
            res = list(map(add, p0, p2)) + list(map(add, p1, p3))
            return list(map(abs, res[1 : out_len + 1]))

        c = (
            list(map(add, p0, p2))
            + list(map(add, p1, p3))
            + list(map(sub, p0, p2))
            + list(map(sub, p1, p3))
        )

    return list(map(abs, c[1 : out_len + 1]))


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    x = list(map(int, data[1 : n + 1]))
    half_n = n >> 1

    m = 1 << (n + half_n - 1).bit_length()
    if m < 8:
        m = 8
    two_n = n << 1
    scale = math.pi / n
    rect = cmath.rect
    chirp_half = [rect(1.0, ((k * k) % two_n) * scale) for k in range(half_n + 1)]
    if n & 1:
        chirp = chirp_half + list(map(neg, chirp_half[half_n:0:-1]))
    else:
        chirp = chirp_half + chirp_half[half_n - 1 : 0 : -1]

    a = [0j] * m
    a[:n] = map(mul, x, map(complex.conjugate, chirp))
    b = [0j] * m
    b[: half_n + 1] = chirp_half
    b[m - n + 1 :] = chirp[n - 1 : 0 : -1]

    mags = pease_r4_convolve_half(a, b, m, half_n)
    best_mag = max(mags)
    best_k = mags.index(best_mag) + 1
    print(f"{best_k} {round(best_mag / m)}")


if __name__ == "__main__":
    main()
