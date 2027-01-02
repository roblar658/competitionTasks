import sys
from math import exp, lgamma, log, log1p, sqrt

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


def zfix(v: float) -> float:
    return 0.0 if -5e-7 < v < 5e-7 else v


def solve() -> None:
    # Strategy 3: Zero-list single-pass streaming per cluster with x0-shifted sum & sum-of-squares
    readline = sys.stdin.buffer.readline
    hdr = readline().split()
    C1 = int(hdr[0])
    C2 = int(hdr[1])
    alpha = float(hdr[2])

    N1 = 0
    sum_m2_1 = 0
    S1 = 0.0
    SSW = 0.0
    m1_list = [0] * C1
    mean1_list = [0.0] * C1
    for i in range(C1):
        mg = int(readline())
        it = map(float, readline().split())
        x0 = next(it)
        s1 = 0.0
        s2 = 0.0
        for v in it:
            u = v - x0
            s1 += u
            s2 += u * u
        ub = s1 / mg
        yg = x0 + ub
        SSW += s2 - s1 * ub
        N1 += mg
        sum_m2_1 += mg * mg
        S1 += mg * yg
        m1_list[i] = mg
        mean1_list[i] = yg

    N2 = 0
    sum_m2_2 = 0
    S2 = 0.0
    m2_list = [0] * C2
    mean2_list = [0.0] * C2
    for i in range(C2):
        mg = int(readline())
        it = map(float, readline().split())
        x0 = next(it)
        s1 = 0.0
        s2 = 0.0
        for v in it:
            u = v - x0
            s1 += u
            s2 += u * u
        ub = s1 / mg
        yg = x0 + ub
        SSW += s2 - s1 * ub
        N2 += mg
        sum_m2_2 += mg * mg
        S2 += mg * yg
        m2_list[i] = mg
        mean2_list[i] = yg

    G = C1 + C2
    N = N1 + N2
    ybar1 = S1 / N1
    ybar2 = S2 / N2

    SSB = 0.0
    for mg, yg in zip(m1_list, mean1_list):
        diff = yg - ybar1
        SSB += mg * diff * diff
    for mg, yg in zip(m2_list, mean2_list):
        diff = yg - ybar2
        SSB += mg * diff * diff

    sp2_naive = (SSW + SSB) / (N - 2)
    t_naive = (ybar1 - ybar2) / sqrt(sp2_naive * (1.0 / N1 + 1.0 / N2))
    p_naive = t_pval_sq(t_naive * t_naive, float(N - 2))

    MSB = SSB / (G - 2)
    MSW = SSW / (N - G)
    m0 = (N - sum_m2_1 / N1 - sum_m2_2 / N2) / (G - 2)
    sig_b2 = (MSB - MSW) / m0 if MSB > MSW else 0.0
    icc = sig_b2 / (sig_b2 + MSW)
    deff = 1.0 + (m0 - 1.0) * icc
    n_eff = N / deff

    mu1 = sum(mean1_list) / C1
    v1 = sum((m - mu1) ** 2 for m in mean1_list) / (C1 - 1)
    mu2 = sum(mean2_list) / C2
    v2 = sum((m - mu2) ** 2 for m in mean2_list) / (C2 - 1)
    a1 = v1 / C1
    a2 = v2 / C2
    se2 = a1 + a2
    t_clust = (mu1 - mu2) / sqrt(se2)
    df_clust = (se2 * se2) / (a1 * a1 / (C1 - 1) + a2 * a2 / (C2 - 1))
    p_clust = t_pval_sq(t_clust * t_clust, df_clust)

    rn = p_naive < alpha
    rc = p_clust < alpha
    if rn and not rc:
        status = "PSEUDOREPLICATION_TRAP"
    elif rn and rc:
        status = "BOTH_REJECT"
    elif (not rn) and rc:
        status = "CLUSTER_ONLY"
    else:
        status = "NEITHER"

    sys.stdout.write(
        f"{zfix(t_naive):.6f} {zfix(p_naive):.6f} {zfix(icc):.6f} {zfix(deff):.6f} {zfix(n_eff):.6f}\n"
        f"{zfix(t_clust):.6f} {zfix(df_clust):.6f} {zfix(p_clust):.6f} {status}\n"
    )


if __name__ == "__main__":
    solve()
