import heapq
import math
import sys
from itertools import repeat
from operator import add, mul, sub


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    N = data[0]
    K_top = data[1]
    x = data[2:]

    M = N >> 1
    Q = N >> 2
    pi = math.pi
    sin = math.sin
    cos = math.cos

    # Sine window using Q-point quarter symmetry:
    # w[j] = sin(pi*(j+0.5)/N) = w[N-1-j], w[2Q-1-j] = cos(pi*(j+0.5)/N) = w[2Q+j]
    step_w = pi / N
    sw = [sin(step_w * (j + 0.5)) for j in range(Q)]
    cw = [cos(step_w * (j + 0.5)) for j in range(Q)]

    # Fold directly into z[0..M-1] without allocating y[0..N-1]:
    # z[p] = -w[3Q+p]*x[3Q+p] - w[3Q-1-p]*x[3Q-1-p]
    #      = -sw[Q-1-p]*x[3Q+p] - cw[Q-1-p]*x[3Q-1-p]
    # z[Q+j] = sw[j]*x[j] - cw[j]*x[2Q-1-j]
    q3 = 3 * Q
    q2 = M
    sw_rev = sw[::-1]
    cw_rev = cw[::-1]
    z = [
        -s * a - c * b
        for s, c, a, b in zip(sw_rev, cw_rev, x[q3:], x[q3 - 1 : q2 - 1 : -1])
    ]
    z.extend(
        s * a - c * b
        for s, c, a, b in zip(sw, cw, x[:Q], x[q2 - 1 : Q - 1 : -1])
    )

    # Parseval energy: sum(X[k]^2) == Q * sum(z[m]^2) (exact in double precision!)
    energy = round(Q * math.sumprod(z, z))

    # Pre/post twiddle factor tw[r] = exp(-i * 2*pi * (r + 1/8) / N)
    step_t = 2.0 * pi / N
    tw = [complex(cos(step_t * (r + 0.125)), -sin(step_t * (r + 0.125))) for r in range(Q)]

    # Build pre-twiddled c[r]
    c = [complex(zr, zi) * tr for zr, zi, tr in zip(z[0::2], z[M - 1 :: -2], tw)]

    # Pease Radix-4 (+ optional initial Radix-2) FFT of length Q
    p_bits = Q.bit_length() - 1
    is_odd = p_bits & 1
    rev = [0]
    weight = Q
    if is_odd:
        weight >>= 1
        rev = [0, weight]
    while weight > 1:
        weight >>= 2
        rev = [v + d * weight for d in range(4) for v in rev]

    a = [c[i] for i in rev]

    # Precompute Q-point FFT twiddles via quarter symmetry (only Q/4 trig calls)
    q4 = Q >> 2
    step_f = 2.0 * pi / Q
    w_q = [complex(cos(step_f * k), -sin(step_f * k)) for k in range(q4)]
    W = w_q + [-1j * v for v in w_q] + [-v for v in w_q] + [1j * v for v in w_q]

    neg1j = repeat(-1j)
    if is_odd:
        a0 = a[0::2]
        a1 = a[1::2]
        a = [*map(add, a0, a1), *map(sub, a0, a1)]
        m = 2
    else:
        a0 = a[0::4]
        a1 = a[1::4]
        a2 = a[2::4]
        a3 = a[3::4]
        t0 = list(map(add, a0, a2))
        t1 = list(map(sub, a0, a2))
        t2 = list(map(add, a1, a3))
        t3 = list(map(mul, map(sub, a1, a3), neg1j))
        a = [*map(add, t0, t2), *map(add, t1, t3), *map(sub, t0, t2), *map(sub, t1, t3)]
        m = 4

    while m < Q:
        p_rep = Q // (m << 2)
        if p_rep == 1:
            w1 = W[:q4]
            w2 = W[: Q >> 1 : 2]
            w3 = W[: 3 * q4 : 3]
        else:
            w1 = [v for v in W[:q4:p_rep] for _ in range(p_rep)]
            w2 = [v for v in W[: Q >> 1 : p_rep << 1] for _ in range(p_rep)]
            w3 = [v for v in W[: 3 * q4 : p_rep * 3] for _ in range(p_rep)]
        a0 = a[0::4]
        a1 = list(map(mul, a[1::4], w1))
        a2 = list(map(mul, a[2::4], w2))
        a3 = list(map(mul, a[3::4], w3))
        t0 = list(map(add, a0, a2))
        t1 = list(map(sub, a0, a2))
        t2 = list(map(add, a1, a3))
        t3 = list(map(mul, map(sub, a1, a3), neg1j))
        a = [*map(add, t0, t2), *map(add, t1, t3), *map(sub, t0, t2), *map(sub, t1, t3)]
        m <<= 2

    # Post-twiddle: Z[s] = a[s] * tw[s]; X[2s] = Z.real, X[M-1-2s] = -Z.imag
    Z_out = map(mul, a, tw)

    # Top K_top selection with exact tie-breaking (-|X[k]|, k)
    # Use a min-heap of size K_top storing (abs_val, -k) so top-K stays O(M) in practice!
    heap = []
    thresh = -1.0
    for s, zv in enumerate(Z_out):
        v1 = abs(zv.real)
        k1 = s << 1
        if len(heap) < K_top:
            heapq.heappush(heap, (v1, -k1))
            if len(heap) == K_top:
                thresh = heap[0][0]
        elif v1 >= thresh:
            if v1 > thresh or -k1 > heap[0][1]:
                heapq.heapreplace(heap, (v1, -k1))
                thresh = heap[0][0]

        v2 = abs(zv.imag)
        k2 = M - 1 - k1
        if len(heap) < K_top:
            heapq.heappush(heap, (v2, -k2))
            if len(heap) == K_top:
                thresh = heap[0][0]
        elif v2 >= thresh:
            if v2 > thresh or -k2 > heap[0][1]:
                heapq.heapreplace(heap, (v2, -k2))
                thresh = heap[0][0]

    heap.sort(key=lambda item: (-item[0], -item[1]))
    top_idx = [-item[1] for item in heap]

    sys.stdout.write(f"{energy}\n")
    sys.stdout.write(" ".join(map(str, top_idx)) + "\n")


if __name__ == "__main__":
    solve()
