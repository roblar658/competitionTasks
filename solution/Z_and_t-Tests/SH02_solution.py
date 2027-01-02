import sys
from math import exp, lgamma, log, log1p, pi, sqrt, sumprod

LOG_SQRT_PI = 0.5 * log(pi)


def _betacf_half_a(a: float, x: float) -> float:
    qab = a + 0.5
    qap = a + 1.0
    qam = a - 1.0
    c = 1.0
    d = 1.0 - qab * x / qap
    if abs(d) < 1e-30:
        d = 1e-30
    d = 1.0 / d
    h = d
    for m in range(1, 201):
        m2 = m + m
        aa = m * (0.5 - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if abs(c) < 1e-30:
            c = 1e-30
        d = 1.0 / d
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if abs(c) < 1e-30:
            c = 1e-30
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < 3e-15:
            break
    return h


def _betacf_a_half(a: float, y: float) -> float:
    qab = 0.5 + a
    c = 1.0
    d = 1.0 - qab * y / 1.5
    if abs(d) < 1e-30:
        d = 1e-30
    d = 1.0 / d
    h = d
    for m in range(1, 201):
        m2 = m + m
        aa = m * (a - m) * y / ((-0.5 + m2) * (0.5 + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if abs(c) < 1e-30:
            c = 1e-30
        d = 1.0 / d
        h *= d * c
        aa = -(0.5 + m) * (qab + m) * y / ((0.5 + m2) * (1.5 + m2))
        d = 1.0 + aa * d
        if abs(d) < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if abs(c) < 1e-30:
            c = 1e-30
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < 3e-15:
            break
    return h


def t_pval(t: float, nu: float) -> float:
    if t == 0.0:
        return 1.0
    a = 0.5 * nu
    t2 = t * t
    denom = nu + t2
    x = nu / denom
    y = t2 / denom
    lx = log1p(-y) if y < 0.5 else log(x)
    ly = log1p(-x) if x < 0.5 else log(y)
    log_b = lgamma(a) + LOG_SQRT_PI - lgamma(a + 0.5)
    bt = exp(a * lx + 0.5 * ly - log_b)
    if x < (a + 1.0) / (a + 2.5):
        return bt * _betacf_half_a(a, x) / a
    return 1.0 - bt * _betacf_a_half(a, y) * 2.0


def _group_stats(arr: list[float], n: int, g: int) -> tuple[float, float, float, float, int]:
    # Returns (mean, ssd, trim_mean, d_yuen, h)
    # Parallel-axis (Steiner) formulation on sorted middle slice
    s_all = sum(arr)
    m_all = s_all / n
    sq_all = sumprod(arr, arr)
    ssd_all = sq_all - s_all * m_all
    if ssd_all <= 1e-6 * sq_all:
        ssd_all = sumprod(d := [x - m_all for x in arr], d)

    if g == 0:
        return m_all, ssd_all, m_all, ssd_all / (n * (n - 1)), n

    arr.sort()
    h = n - 2 * g
    mid = arr[g : n - g]
    sm = sum(mid)
    mt = sm / h
    lo = mid[0]
    hi = mid[-1]
    w_bar = (sm + g * (lo + hi)) / n

    # Compute SSD of middle around trimmed mean mt via adaptive sumprod, then shift to w_bar via Steiner
    sqm = sumprod(mid, mid)
    ssd_mid = sqm - sm * mt
    if ssd_mid <= 1e-6 * sqm:
        dm = [x - mt for x in mid]
        ssd_mid = sumprod(dm, dm)
    ssd_w = ssd_mid + h * (mt - w_bar) ** 2 + g * ((lo - w_bar) ** 2 + (hi - w_bar) ** 2)
    return m_all, ssd_all, mt, ssd_w / (h * (h - 1)), h


def solve() -> None:
    rl = sys.stdin.buffer.readline
    first = rl().strip()
    if not first:
        return
    q_cnt = int(first)
    out = []
    for _ in range(q_cnt):
        hdr = rl().split()
        while not hdr:
            hdr = rl().split()
        n1 = int(hdr[0])
        n2 = int(hdr[1])
        trim_pct = int(hdr[2])
        alpha = float(hdr[3])

        xs = list(map(float, rl().split()))
        ys = list(map(float, rl().split()))

        g1 = (trim_pct * n1) // 100
        g2 = (trim_pct * n2) // 100

        mx, ssd1, mxt, d1, h1 = _group_stats(xs, n1, g1)
        my, ssd2, myt, d2, h2 = _group_stats(ys, n2, g2)

        diff = mx - my
        df_s = float(n1 + n2 - 2)
        t_s = diff / sqrt(((ssd1 + ssd2) / df_s) * (1.0 / n1 + 1.0 / n2))
        p_s = t_pval(t_s, df_s)

        v1 = ssd1 / ((n1 - 1) * n1)
        v2 = ssd2 / ((n2 - 1) * n2)
        vsum = v1 + v2
        t_w = diff / sqrt(vsum)
        df_w = (vsum * vsum) / (v1 * v1 / (n1 - 1) + v2 * v2 / (n2 - 1))
        p_w = t_pval(t_w, df_w)

        if g1 == 0 and g2 == 0:
            t_y, df_y, p_y = t_w, df_w, p_w
        else:
            dsum = d1 + d2
            t_y = (mxt - myt) / sqrt(dsum)
            df_y = (dsum * dsum) / (d1 * d1 / (h1 - 1) + d2 * d2 / (h2 - 1))
            p_y = t_pval(t_y, df_y)

        if abs(t_y) < 5e-13:
            t_y = 0.0
        verdict = (
            ("R" if p_y < alpha else "K")
            + ("R" if p_s < alpha else "K")
            + ("R" if p_w < alpha else "K")
        )
        out.append(f"{t_y:.6f} {df_y:.6f} {p_y:.6f} {p_s:.6f} {p_w:.6f} {verdict}\n")

    sys.stdout.write("".join(out))


if __name__ == "__main__":
    solve()
