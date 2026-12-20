import sys
from math import sumprod
from operator import sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    budget = int(data[1])
    nn = n * n
    flat_x = list(map(int, data[2 : 2 + nn]))

    if budget == 0:
        print(f"0 0 {sumprod(flat_x, flat_x)}")
        return

    # Flat 1D buffer fused 2x2 Haar S-transform (LL, LH, HL, HH in one pass per level!)
    c = flat_x[:]
    m = n
    while m >= 2:
        half = m >> 1
        tmp = [0] * (m * m)
        for r in range(half):
            r0 = (r << 1) * n
            r1 = r0 + n
            dst_top = r * m
            dst_bot = (half + r) * m
            for j in range(half):
                j2 = j << 1
                a = c[r0 + j2]
                b = c[r0 + j2 + 1]
                u = c[r1 + j2]
                v = c[r1 + j2 + 1]
                s0 = (a + b) >> 1
                d0 = a - b
                s1 = (u + v) >> 1
                d1 = u - v
                tmp[dst_top + j] = (s0 + s1) >> 1
                tmp[dst_top + half + j] = (d0 + d1) >> 1
                tmp[dst_bot + j] = s0 - s1
                tmp[dst_bot + half + j] = d0 - d1
        for r in range(m):
            c[r * n : r * n + m] = tmp[r * m : (r + 1) * m]
        m = half

    abs_c = list(map(abs, c))
    m_max = max(abs_c)
    if m_max == 0:
        print("0 0 0")
        return

    b_max = m_max.bit_length() - 1
    cnt_msb = [0] * (b_max + 1)
    for v in abs_c:
        if v:
            cnt_msb[v.bit_length() - 1] += 1

    rem = budget
    bits_used = 0
    sig_count = 0
    stop_p = -1
    for p in range(b_max, -1, -1):
        need = nn + cnt_msb[p]
        if rem >= need:
            rem -= need
            bits_used += need
            sig_count += cnt_msb[p]
        else:
            stop_p = p
            break

    if stop_p == -1:
        print(f"{bits_used} {sig_count} 0")
        return

    high_thresh = 1 << (stop_p + 1)
    tp = 1 << stop_p
    mask = ~(high_thresh - 1)
    c_hat = [
        ((av & mask) if cv > 0 else -(av & mask)) if av >= high_thresh else 0
        for cv, av in zip(c, abs_c)
    ]

    for i in range(nn):
        av = abs_c[i]
        if av >= high_thresh:
            continue
        if rem == 0:
            break
        rem -= 1
        bits_used += 1
        if av >= tp:
            if rem == 0:
                break
            rem -= 1
            bits_used += 1
            sig_count += 1
            c_hat[i] = tp if c[i] > 0 else -tp

    if rem > 0:
        for i in range(nn):
            av = abs_c[i]
            if av < high_thresh:
                continue
            if rem == 0:
                break
            rem -= 1
            bits_used += 1
            if av & tp:
                c_hat[i] += tp if c[i] > 0 else -tp

    # Fused inverse 2x2 Haar S-transform
    m = 2
    while m <= n:
        half = m >> 1
        tmp = [0] * (m * m)
        for r in range(half):
            src_top = r * n
            src_bot = (half + r) * n
            dst0 = (r << 1) * m
            dst1 = dst0 + m
            for j in range(half):
                ll = c_hat[src_top + j]
                lh = c_hat[src_top + half + j]
                hl = c_hat[src_bot + j]
                hh = c_hat[src_bot + half + j]
                s1 = ll - (hl >> 1)
                s0 = s1 + hl
                d1 = lh - (hh >> 1)
                d0 = d1 + hh
                b = s0 - (d0 >> 1)
                a = b + d0
                v = s1 - (d1 >> 1)
                u = v + d1
                j2 = j << 1
                tmp[dst0 + j2] = a
                tmp[dst0 + j2 + 1] = b
                tmp[dst1 + j2] = u
                tmp[dst1 + j2 + 1] = v
        for r in range(m):
            c_hat[r * n : r * n + m] = tmp[r * m : (r + 1) * m]
        m <<= 1

    diffs = list(map(sub, flat_x, c_hat))
    print(f"{bits_used} {sig_count} {sumprod(diffs, diffs)}")


if __name__ == "__main__":
    main()
