import sys
from itertools import islice, repeat
from math import exp, lgamma, log, log1p, sqrt, sumprod
from operator import sub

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
    # Strategy 2: Direct unshifted C-level sumprod on x with automatic cancellation guard
    # (skips allocating/computing centered list d whenever mean^2 is not extreme)
    readline = sys.stdin.buffer.readline
    p1 = readline().split()
    n = int(p1[0])
    mu0 = float(p1[1])
    alpha = float(p1[2])

    x = list(map(float, sys.stdin.buffer.read().split()))
    s1 = sum(x)
    xb = s1 / n
    s2 = sumprod(x, x)
    ss = s2 - s1 * xb
    if ss <= 1e-5 * s2:
        d = list(map(sub, x, repeat(xb)))
        ss = sumprod(d, d)
        cov1 = sumprod(islice(d, n - 1), islice(d, 1, None))
    else:
        sp = sumprod(islice(x, n - 1), islice(x, 1, None))
        cov1 = sp - (n + 1) * xb * xb + xb * (x[0] + x[-1])

    var = ss / (n - 1)
    t_naive = (xb - mu0) / sqrt(var / n)
    p_naive = t_pval_sq(t_naive * t_naive, n - 1.0)

    rho1 = cov1 / ss
    if abs(rho1) < 1e-15:
        vif = 1.0
    else:
        omr = 1.0 - rho1
        vif = (1.0 + rho1) / omr - (2.0 * rho1 * (1.0 - rho1 ** n)) / (n * omr * omr)
    n_eff = n / vif
    t_corr = t_naive / sqrt(vif)
    df_corr = n_eff - 1.0 if n_eff > 2.0 else 1.0
    p_corr = t_pval_sq(t_corr * t_corr, df_corr)

    rn = p_naive < alpha
    rc = p_corr < alpha
    if rn and not rc:
        verdict = "FALSE_ALARM"
    elif (not rn) and rc:
        verdict = "MISSED_EFFECT"
    elif rn and rc:
        verdict = "BOTH_REJECT"
    else:
        verdict = "BOTH_ACCEPT"

    sys.stdout.write(
        f"{zfix(rho1):.6f} {zfix(vif):.6f} {zfix(n_eff):.6f}\n"
        f"{zfix(t_naive):.6f} {zfix(p_naive):.6f}\n"
        f"{zfix(t_corr):.6f} {zfix(p_corr):.6f}\n"
        f"{verdict}\n"
    )


if __name__ == "__main__":
    solve()
