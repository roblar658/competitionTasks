import sys
from array import array
from bisect import bisect_left, bisect_right
from itertools import repeat
from math import comb, exp, lgamma, log, log1p, sqrt, sumprod
from operator import add, sub

HALF_LOG_PI = 0.5723649429247001


def betacf(a: float, b: float, x: float) -> float:
    qab = a + b
    qap = a + 1.0
    qam = a - 1.0
    c = 1.0
    d = 1.0 - qab * x / qap
    if abs(d) < 1e-300:
        d = 1e-300
    d = 1.0 / d
    h = d
    for m in range(1, 301):
        m2 = m + m
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-300:
            d = 1e-300
        c = 1.0 + aa / c
        if abs(c) < 1e-300:
            c = 1e-300
        d = 1.0 / d
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-300:
            d = 1e-300
        c = 1.0 + aa / c
        if abs(c) < 1e-300:
            c = 1e-300
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < 1e-15:
            break
    return h


def t_pval_sq(t2: float, df: float) -> float:
    if t2 <= 0.0:
        return 1.0
    a = 0.5 * df
    b = 0.5
    denom = df + t2
    x = df / denom
    y = t2 / denom
    if x <= 0.0:
        return 0.0
    if y <= 0.0:
        return 1.0
    lx = log1p(-y) if y < 0.5 else log(x)
    ly = log1p(-x) if x < 0.5 else log(y)
    bt = exp(lgamma(a + b) - lgamma(a) - HALF_LOG_PI + a * lx + b * ly)
    if x < (a + 1.0) / (a + b + 2.0):
        return bt * betacf(a, b, x) / a
    return 1.0 - bt * betacf(b, a, y) / b


def bigint_packed_dp(b: list[int], k_target: int, hi_s: int, lo_s: int) -> int:
    # 64-bit packed polynomial DP in C big-int arithmetic (each slot is a uint64 count!)
    dp = [0] * (k_target + 1)
    dp[0] = 1
    for i, v in enumerate(b):
        shift = v << 6
        top = i + 1 if i + 1 < k_target else k_target
        for k in range(top, 0, -1):
            dp[k] += dp[k - 1] << shift
    poly = dp[k_target]
    n_slots = (poly.bit_length() + 63) >> 6
    if n_slots == 0:
        return 0
    arr = array("Q")
    arr.frombytes(poly.to_bytes(n_slots << 3, sys.byteorder))
    ans = 0
    if hi_s <= 0:
        ans += sum(arr)
    elif hi_s < n_slots:
        ans += sum(arr[hi_s:])
    if lo_s >= n_slots - 1:
        ans += sum(arr)
    elif lo_s >= 0:
        ans += sum(arr[: lo_s + 1])
    return ans


def build_sorted_buckets(arr: list[int], k_max: int) -> list[list[int]]:
    m = len(arr)
    lim = m if m < k_max else k_max
    buckets: list[list[int]] = [[] for _ in range(lim + 1)]
    buckets[0] = [0]
    for i, v in enumerate(arr):
        top = i + 1 if i + 1 < lim else lim
        for k in range(top, 0, -1):
            bk = buckets[k]
            prev = buckets[k - 1]
            if not bk:
                buckets[k] = list(map(add, prev, repeat(v)))
            else:
                bk.extend(map(add, prev, repeat(v)))
                bk.sort()
    return buckets


def count_ge_shrink(lb: list[int], rb: list[int], thr: int) -> int:
    # Monotonically shrinking upper bound on bisect_left as u increases in sorted lb
    nl = len(lb)
    nr = len(rb)
    if lb[-1] + rb[-1] < thr:
        return 0
    if lb[0] + rb[0] >= thr:
        return nl * nr
    i0 = bisect_left(lb, thr - rb[-1])
    i1 = bisect_left(lb, thr - rb[0])
    ans = (nl - i1) * nr
    hi = nr
    for i in range(i0, i1):
        hi = bisect_left(rb, thr - lb[i], 0, hi)
        ans += nr - hi
    return ans


def count_le_shrink(lb: list[int], rb: list[int], thr: int) -> int:
    nl = len(lb)
    nr = len(rb)
    if lb[0] + rb[0] > thr:
        return 0
    if lb[-1] + rb[-1] <= thr:
        return nl * nr
    j0 = bisect_right(lb, thr - rb[-1])
    j1 = bisect_right(lb, thr - rb[0])
    ans = j0 * nr
    hi = nr
    for i in range(j0, j1):
        hi = bisect_right(rb, thr - lb[i], 0, hi)
        ans += hi
    return ans


def zfix(v: float) -> float:
    return 0.0 if -5e-7 < v < 5e-7 else v


def solve() -> None:
    # Strategy 3: Hybrid 64-bit packed BigInt polynomial DP (when value span is small) +
    #             element-fixed MITM with shrinking-bound bisect_left/right fallback (when span is large)
    readline = sys.stdin.buffer.readline
    p = readline().split()
    n1 = int(p[0])
    n2 = int(p[1])
    x = list(map(int, readline().split()))
    y = list(map(int, readline().split()))

    N = n1 + n2
    sx = sum(x)
    sy = sum(y)
    s_tot = sx + sy

    mx = sx / n1
    my = sy / n2
    dx = list(map(sub, x, repeat(mx)))
    dy = list(map(sub, y, repeat(my)))
    sp2 = (sumprod(dx, dx) + sumprod(dy, dy)) / (N - 2)
    t_stud = (mx - my) / sqrt(sp2 * (1.0 / n1 + 1.0 / n2))
    p_stud = t_pval_sq(t_stud * t_stud, float(N - 2))

    denom = comb(N, n1)
    T = abs(N * sx - n1 * s_tot)
    if T == 0:
        cnt = denom
    else:
        s_hi = (n1 * s_tot + T + N - 1) // N
        s_lo = (n1 * s_tot - T) // N
        a = x + y
        a.sort()

        if n1 == n2:
            med = a[N >> 1]
            e = a.pop() if (a[-1] - med >= med - a[0]) else a.pop(0)
            k_target = n1 - 1
            hi_t = s_hi - e
            lo_t = s_lo - e
            mult = 2
        else:
            if n1 <= n2:
                k_target = n1
                hi_t = s_hi
                lo_t = s_lo
            else:
                k_target = n2
                hi_t = s_tot - s_lo
                lo_t = s_tot - s_hi
            mult = 1

        mn = a[0]
        # Check shifted max sum for k_target elements
        max_k_shifted = sum(a[-k_target:]) - k_target * mn if k_target > 0 else 0
        # Use C big-int packed DP whenever max_k_shifted <= 20000 (handles huge N with small range in ~1ms!)
        if max_k_shifted <= 20000:
            b = [v - mn for v in a]
            tot_c = bigint_packed_dp(b, k_target, hi_t - k_target * mn, lo_t - k_target * mn)
            cnt = mult * tot_c
        else:
            m = len(a)
            mL = m // 2
            mR = m - mL
            st = mL // 2
            R_arr = a[st : st + mR]
            L_arr = a[:st] + a[st + mR :]
            L_b = build_sorted_buckets(L_arr, k_target)
            R_b = build_sorted_buckets(R_arr, k_target)
            k_min = k_target - mR if k_target > mR else 0
            k_max = mL if mL < k_target else k_target
            tot_c = 0
            for k in range(k_min, k_max + 1):
                lb = L_b[k]
                rb = R_b[k_target - k]
                tot_c += count_ge_shrink(lb, rb, hi_t) + count_le_shrink(lb, rb, lo_t)
            cnt = mult * tot_c

    p_perm = cnt / denom
    abs_diff = abs(p_perm - p_stud)
    sys.stdout.write(
        f"{cnt} {denom} {zfix(p_perm):.6f} {zfix(t_stud):.6f} {zfix(p_stud):.6f} {zfix(abs_diff):.6f}\n"
    )


if __name__ == "__main__":
    solve()
