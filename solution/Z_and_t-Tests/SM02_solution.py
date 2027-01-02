import sys
from math import atan, exp, lgamma, log, log1p, pi, sqrt, sumprod

LOG_SQRT_PI = 0.5 * log(pi)
TWO_OVER_PI = 2.0 / pi


def _var_sum_adaptive(xs: list[float], n: int) -> tuple[float, float]:
    sx = sum(xs)
    mx = sx / n
    sq = sumprod(xs, xs)
    ss = sq - sx * mx
    if ss <= 1e-6 * sq:
        dx = [x - mx for x in xs]
        ss = sumprod(dx, dx)
    return mx, ss


def _hill395_int(t: float, n: int) -> float:
    # Exact finite trigonometric/algebraic recursion (Hill ACM 395) for small integer df
    a = abs(t)
    y = a * a / n
    b = 1.0 + y
    if n == 1:
        return 1.0 - TWO_OVER_PI * atan(a)
    if n & 1:
        # Odd n >= 3
        inv_b = 1.0 / b
        term = 1.0
        s = 1.0
        for j in range(2, n - 1, 2):
            term *= j * inv_b / (j + 1)
            s += term
        return 1.0 - TWO_OVER_PI * (atan(a / sqrt(n)) + a * sqrt(n) * inv_b * s / n)
    else:
        # Even n >= 2
        inv_b = 1.0 / b
        term = 1.0
        s = 1.0
        for j in range(1, n - 1, 2):
            term *= j * inv_b / (j + 1)
            s += term
        return 1.0 - (a / sqrt(n * b)) * s


def _betacf(a: float, b: float, x: float) -> float:
    qab = a + b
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
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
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


def t_pval(t: float, nu: float, log_b: float) -> float:
    if t == 0.0:
        return 1.0
    a = 0.5 * nu
    t2 = t * t
    denom = nu + t2
    x = nu / denom
    y = t2 / denom
    lx = log1p(-y) if y < 0.5 else log(x)
    ly = log1p(-x) if x < 0.5 else log(y)
    bt = exp(a * lx + 0.5 * ly - log_b)
    if x < (a + 1.0) / (a + 2.5):
        return bt * _betacf(a, 0.5, x) / a
    return 1.0 - bt * _betacf(0.5, a, y) * 2.0


def t_crit_95_newton(nu: float, log_b: float) -> float:
    alpha = 0.05
    if nu < 2.5:
        x0 = (0.5 * alpha * nu * exp(log_b)) ** (2.0 / nu)
        x0 = min(max(x0, 1e-12), 0.9999)
        t = sqrt(nu * (1.0 - x0) / x0)
    else:
        z = 1.959963984540054
        z2 = z * z
        in_ = 1.0 / nu
        t = z * (
            1.0
            + in_
            * (
                (z2 + 1.0) * 0.25
                + in_
                * (
                    ((5.0 * z2 + 16.0) * z2 + 3.0) / 96.0
                    + in_ * ((((3.0 * z2 + 19.0) * z2 + 17.0) * z2 - 15.0) / 384.0)
                )
            )
        )
    log_c = -log_b - 0.5 * log(nu)
    lo = 0.0
    hi = float("inf")
    for _ in range(35):
        p = t_pval(t, nu, log_b)
        err = p - alpha
        if err > 0.0:
            lo = t
        else:
            hi = t
        if abs(err) <= 1e-15:
            break
        t2 = t * t
        denom = nu + t2
        y = t2 / denom
        lx = log1p(-y) if y < 0.5 else log(nu / denom)
        dp = -2.0 * exp(log_c + 0.5 * (nu + 1.0) * lx)
        nt = t - err / dp
        if nt <= lo or nt >= hi:
            nt = 0.5 * (lo + hi) if hi < 1e300 else t * 2.0
        if abs(nt - t) <= 1e-14 * (1.0 + abs(t)):
            return nt
        t = nt
    return t


def solve() -> None:
    rl = sys.stdin.buffer.readline
    hdr = rl().split()
    if not hdr:
        return
    n1 = int(hdr[0])
    n2 = int(hdr[1])
    alpha = float(hdr[2])

    xs = list(map(float, rl().split()))
    ys = list(map(float, rl().split()))

    mx, ss1 = _var_sum_adaptive(xs, n1)
    my, ss2 = _var_sum_adaptive(ys, n2)
    d = mx - my

    df1 = n1 - 1
    df2 = n2 - 1
    nu_p_int = n1 + n2 - 2
    nu_p = float(nu_p_int)
    sp2 = (ss1 + ss2) / nu_p
    se_p = sqrt(sp2 * (1.0 / n1 + 1.0 / n2))
    t_p = d / se_p
    if nu_p_int <= 30 and abs(t_p) < 6.0:
        p_p = _hill395_int(t_p, nu_p_int)
        if p_p < 0.0:
            p_p = 0.0
    else:
        ap = 0.5 * nu_p
        p_p = t_pval(t_p, nu_p, lgamma(ap) + LOG_SQRT_PI - lgamma(ap + 0.5))

    v1 = ss1 / (df1 * n1)
    v2 = ss2 / (df2 * n2)
    vsum = v1 + v2
    se_w = sqrt(vsum)
    t_w = d / se_w
    nu_w = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2)
    aw = 0.5 * nu_w
    log_bw = lgamma(aw) + LOG_SQRT_PI - lgamma(aw + 0.5)
    p_w = t_pval(t_w, nu_w, log_bw)

    t_star = t_crit_95_newton(nu_w, log_bw)
    hw = t_star * se_w
    ci_lo = d - hw
    ci_hi = d + hw

    rp = p_p < alpha
    rw = p_w < alpha
    cls = (
        "BOTH_REJECT"
        if (rp and rw)
        else ("POOLED_ONLY" if rp else ("WELCH_ONLY" if rw else "BOTH_FAIL"))
    )

    if abs(t_p) < 5e-13:
        t_p = 0.0
    if abs(t_w) < 5e-13:
        t_w = 0.0
    if abs(ci_lo) < 5e-13:
        ci_lo = 0.0
    if abs(ci_hi) < 5e-13:
        ci_hi = 0.0

    sys.stdout.write(
        f"{t_p:.6f} {p_p:.6f}\n"
        f"{t_w:.6f} {nu_w:.6f} {p_w:.6f}\n"
        f"{ci_lo:.6f} {ci_hi:.6f}\n"
        f"{cls}\n"
    )


if __name__ == "__main__":
    solve()
