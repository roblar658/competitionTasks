import math
import sys
from itertools import accumulate, chain, compress, repeat
from operator import add, attrgetter, ge, itemgetter, mul, neg, sub


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return

    n = data[0]
    m = n >> 3
    q = n >> 2
    q2 = n >> 1
    q3 = q2 + q
    m2, m3, m4, m5, m6, m7 = q, m + q, q2, q2 + m, q3, q3 + m
    x = data[1 : 1 + n]
    y = data[1 + n : 1 + 2 * n]

    # Bit-reversering + C-permutasjon via itemgetter
    rev = [0]
    step = q2
    while step:
        rev.extend(list(map(add, rev, repeat(step))))
        step >>= 1
    permute = itemgetter(*rev)

    # Twiddle-tabell av lengde 7N/8 fra én enkelt cos/sin
    two_pi_over_n = 2.0 * math.pi / n
    w1 = complex(math.cos(-two_pi_over_n), math.sin(-two_pi_over_n))
    w_q = list(accumulate(repeat(w1, q - 1), mul, initial=1.0 + 0.0j))
    neg_j = repeat(-1j)
    pos_j = repeat(1j)
    w_fwd = (
        w_q
        + list(map(mul, w_q, neg_j))
        + list(map(neg, w_q))
        + list(map(mul, w_q[:m], pos_j))
    )

    # Radix-8 Pease DIF-steg (kun 4 steg totalt for N = 4096)
    r8_stages = []
    r = 1
    while r < m:
        if r == 1:
            r8_stages.append((
                w_fwd[:m],
                w_fwd[:m2:2],
                w_fwd[:m3:3],
                w_fwd[:m4:4],
                w_fwd[:m5:5],
                w_fwd[:m6:6],
                w_fwd[:m7:7],
            ))
        else:
            rep_r = repeat(r)
            r8_stages.append((
                list(chain.from_iterable(map(repeat, w_fwd[:m:r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m2 : 2 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m3 : 3 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m4 : 4 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m5 : 5 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m6 : 6 * r], rep_r))),
                list(chain.from_iterable(map(repeat, w_fwd[:m7 : 7 * r], rep_r))),
            ))
        r <<= 3
    final_radix = n // r

    s2 = math.sqrt(0.5)
    rep_s2 = repeat(s2)
    rep_neg_is2 = repeat(complex(0.0, -s2))

    def pease_fft(a: list[complex]) -> tuple[complex, ...]:
        for tw1, tw2, tw3, tw4, tw5, tw6, tw7 in r8_stages:
            a0 = a[:m]
            a1 = a[m:m2]
            a2 = a[m2:m3]
            a3 = a[m3:m4]
            a4 = a[m4:m5]
            a5 = a[m5:m6]
            a6 = a[m6:m7]
            a7 = a[m7:]

            u0 = list(map(add, a0, a4))
            v0 = list(map(sub, a0, a4))
            u1 = list(map(add, a1, a5))
            v1 = list(map(sub, a1, a5))
            u2 = list(map(add, a2, a6))
            v2 = list(map(sub, a2, a6))
            u3 = list(map(add, a3, a7))
            v3 = list(map(sub, a3, a7))

            e0 = list(map(add, u0, u2))
            e1 = list(map(sub, u0, u2))
            e2 = list(map(add, u1, u3))
            e3 = list(map(mul, map(sub, u1, u3), neg_j))

            v2j = list(map(mul, v2, neg_j))
            p0 = list(map(add, v0, v2j))
            p1 = list(map(sub, v0, v2j))
            d1 = list(map(mul, map(sub, v1, v3), rep_s2))
            s1 = list(map(mul, map(add, v1, v3), rep_neg_is2))
            o1 = list(map(add, d1, s1))
            o3 = list(map(sub, s1, d1))

            a[::8] = map(add, e0, e2)
            a[1::8] = map(mul, map(sub, e0, e2), tw4)
            a[2::8] = map(mul, map(add, e1, e3), tw2)
            a[3::8] = map(mul, map(sub, e1, e3), tw6)
            a[4::8] = map(mul, map(add, p0, o1), tw1)
            a[5::8] = map(mul, map(sub, p0, o1), tw5)
            a[6::8] = map(mul, map(add, p1, o3), tw3)
            a[7::8] = map(mul, map(sub, p1, o3), tw7)

        if final_radix == 8:
            a0 = a[:m]
            a1 = a[m:m2]
            a2 = a[m2:m3]
            a3 = a[m3:m4]
            a4 = a[m4:m5]
            a5 = a[m5:m6]
            a6 = a[m6:m7]
            a7 = a[m7:]

            u0 = list(map(add, a0, a4))
            v0 = list(map(sub, a0, a4))
            u1 = list(map(add, a1, a5))
            v1 = list(map(sub, a1, a5))
            u2 = list(map(add, a2, a6))
            v2 = list(map(sub, a2, a6))
            u3 = list(map(add, a3, a7))
            v3 = list(map(sub, a3, a7))

            e0 = list(map(add, u0, u2))
            e1 = list(map(sub, u0, u2))
            e2 = list(map(add, u1, u3))
            e3 = list(map(mul, map(sub, u1, u3), neg_j))

            v2j = list(map(mul, v2, neg_j))
            p0 = list(map(add, v0, v2j))
            p1 = list(map(sub, v0, v2j))
            d1 = list(map(mul, map(sub, v1, v3), rep_s2))
            s1 = list(map(mul, map(add, v1, v3), rep_neg_is2))
            o1 = list(map(add, d1, s1))
            o3 = list(map(sub, s1, d1))

            a[::8] = map(add, e0, e2)
            a[1::8] = map(sub, e0, e2)
            a[2::8] = map(add, e1, e3)
            a[3::8] = map(sub, e1, e3)
            a[4::8] = map(add, p0, o1)
            a[5::8] = map(sub, p0, o1)
            a[6::8] = map(add, p1, o3)
            a[7::8] = map(sub, p1, o3)
        elif final_radix == 4:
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

    # 1. FFT #1: pakk x + i*y og hent ut U[k] = 4*i*C[k] direkte (sparer j-multiplikasjoner)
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

    # 2. FFT #2: hele 2N-grovsøket (uten DC) i ÉN enkelt pakket fremover-FFT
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

    # DC fjernet -> nærmeste 2N-punkt er garantert >= cos(pi/4) ~ 70.7 % av maks
    max_val = max(coarse)
    if max_val <= 0.0:
        print(0)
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

    # 3. Sikret sekantmetode kun på R'(tau) = 0 (ingen R''-summer, lat accumulate)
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

    print(round(100.0 * best_tau) % (100 * n))


if __name__ == "__main__":
    solve()
