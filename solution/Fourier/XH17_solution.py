import math
import sys
from itertools import accumulate, chain, compress, repeat
from operator import add, attrgetter, ge, itemgetter, mul, neg, sub


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return

    n = data[0]
    q = n >> 2
    q2 = n >> 1
    q3 = q2 + q
    x = data[1 : 1 + n]
    y = data[1 + n : 1 + 2 * n]

    rev = [0]
    step = q2
    while step:
        rev.extend(list(map(add, rev, repeat(step))))
        step >>= 1
    permute = itemgetter(*rev)

    two_pi_over_n = 2.0 * math.pi / n
    w1 = complex(math.cos(-two_pi_over_n), math.sin(-two_pi_over_n))
    w_q = list(accumulate(repeat(w1, q - 1), mul, initial=1.0 + 0.0j))
    neg_j = repeat(-1j)
    w_fwd = w_q + list(map(mul, w_q, neg_j)) + list(map(neg, w_q))

    # Radix-4 Pease DIF stages
    r4_stages = []
    r = 1
    while r < q:
        if r == 1:
            r4_stages.append((w_fwd[:q], w_fwd[:q2:2], w_fwd[:q3:3]))
        else:
            rep_r = repeat(r)
            r4_stages.append((
                list(chain.from_iterable(map(repeat, w_fwd[:q:r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:q2 : 2 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:q3 : 3 * r], rep_r))),
            ))
        r <<= 2
    final_radix = n // r

    def pease_fft(a: list[complex]) -> tuple[complex, ...]:
        for tw1, tw2, tw3 in r4_stages:
            a0 = a[:q]
            a1 = a[q:q2]
            a2 = a[q2:q3]
            a3 = a[q3:]
            t0 = list(map(add, a0, a2))
            t1 = list(map(sub, a0, a2))
            t2 = list(map(add, a1, a3))
            t3 = list(map(mul, map(sub, a1, a3), neg_j))
            a[::4] = map(add, t0, t2)
            a[1::4] = map(mul, map(sub, t0, t2), tw2)
            a[2::4] = map(mul, map(add, t1, t3), tw1)
            a[3::4] = map(mul, map(sub, t1, t3), tw3)

        if final_radix == 4:
            a0 = a[:q]
            a1 = a[q:q2]
            a2 = a[q2:q3]
            a3 = a[q3:]
            t0 = list(map(add, a0, a2))
            t1 = list(map(sub, a0, a2))
            t2 = list(map(add, a1, a3))
            t3 = list(map(mul, map(sub, a1, a3), neg_j))
            a[::4] = map(add, t0, t2)
            a[1::4] = map(sub, t0, t2)
            a[2::4] = map(add, t1, t3)
            a[3::4] = map(sub, t1, t3)
        else:
            u = a[:q2]
            v = a[q2:]
            a[::2] = map(add, u, v)
            a[1::2] = map(sub, u, v)
        return permute(a)

    conj = complex.conjugate
    Z = pease_fft(list(map(complex, x, y)))
    c_nyq = 4.0 * Z[q2].real * Z[q2].imag
    z_pos = Z[1:q2]
    z_neg = Z[n - 1 : q2 : -1]
    u_pos = list(
        map(
            mul,
            map(add, map(conj, z_pos), z_neg),
            map(sub, z_pos, map(conj, z_neg)),
        )
    )

    ang_h = math.pi / n
    wh1 = complex(math.cos(ang_h), math.sin(ang_h))
    v_pos = list(
        map(
            mul,
            u_pos,
            accumulate(
                repeat(wh1, q2 - 2),
                mul,
                initial=complex(math.sin(ang_h), -math.cos(ang_h)),
            ),
        )
    )

    H = [0j] * n
    H[q2] = complex(0.0, c_nyq)
    H[n - 1 : q2 : -1] = map(add, v_pos, u_pos)
    H[1:q2] = map(conj, map(sub, v_pos, u_pos))
    res = pease_fft(H)

    m_size = n << 1
    coarse = [0.0] * m_size
    coarse[0::2] = map(attrgetter("imag"), res)
    coarse[1::2] = map(attrgetter("real"), res)

    max_val = max(coarse)
    if max_val <= 0.0:
        sys.stdout.write("0\n")
        return

    hits = list(compress(range(m_size), map(ge, coarse, repeat(max_val * 0.65))))
    candidates = [
        (coarse[idx], idx)
        for idx in hits
        if coarse[idx] >= coarse[idx - 1] and coarse[idx] >= coarse[(idx + 1) % m_size]
    ]
    multi = len(candidates) > 1
    if multi:
        candidates.sort(reverse=True)

    # Safeguarded secant method on R'(tau) = 0
    ku_pos = list(map(mul, u_pos, range(1, q2)))
    half_pi_over_n = 0.5 * math.pi / n
    q2_minus_1 = q2 - 1

    best_val = -float("inf")
    best_tau = 0.0

    for _, idx in candidates[:8]:
        lo = (idx - 1) * 0.5
        hi = (idx + 1) * 0.5

        v_l = coarse[idx - 1]
        v_c = coarse[idx]
        v_r = coarse[(idx + 1) % m_size]
        denom = v_l - 2.0 * v_c + v_r
        if denom < -1e-12:
            offset = 0.5 * (v_l - v_r) / denom
            tau = (idx + offset) * 0.5 if -0.5 <= offset <= 0.5 else idx * 0.5
        else:
            tau = idx * 0.5

        prev_tau = 0.0
        prev_dr = 0.0
        has_prev = False

        for _ in range(16):
            theta = two_pi_over_n * tau
            z = complex(math.cos(theta), math.sin(theta))
            dr = (
                2.0 * sum(map(mul, ku_pos, accumulate(repeat(z, q2_minus_1), mul)), 0j).real
                - q2 * c_nyq * math.sin(math.pi * tau)
            )
            if dr > 0.0:
                lo = tau
            elif dr < 0.0:
                hi = tau
            else:
                break

            if has_prev:
                dt = tau - prev_tau
                dd = dr - prev_dr
                if dd * dt < 0.0:
                    nxt = tau - dr * (dt / dd)
                    if not (lo < nxt < hi):
                        nxt = 0.5 * (lo + hi)
                else:
                    nxt = 0.5 * (lo + hi)
            elif denom < -1e-12:
                nxt = tau - half_pi_over_n * (dr / denom)
                if not (lo < nxt < hi):
                    nxt = 0.5 * (lo + hi)
            else:
                nxt = 0.5 * (lo + hi)

            if abs(nxt - tau) < 1e-6:
                tau = nxt
                break

            prev_tau = tau
            prev_dr = dr
            has_prev = True
            tau = nxt

        if not multi:
            best_tau = tau
            break

        theta = two_pi_over_n * tau
        z = complex(math.cos(theta), math.sin(theta))
        val = (
            2.0 * sum(map(mul, u_pos, accumulate(repeat(z, q2_minus_1), mul)), 0j).imag
            + c_nyq * math.cos(math.pi * tau)
        )
        if val > best_val:
            best_val = val
            best_tau = tau

    sys.stdout.write(f"{round(100.0 * best_tau) % (100 * n)}\n")


if __name__ == "__main__":
    solve()
