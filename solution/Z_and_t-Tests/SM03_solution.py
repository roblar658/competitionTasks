import sys
from math import erfc, exp, lgamma, log, log1p, pi, sqrt, sumprod

LOG_SQRT_PI = 0.5 * log(pi)
SQRT2PI = sqrt(2.0 * pi)
INV_SQRT2 = 1.0 / sqrt(2.0)


def norm_ppf_upper(q: float) -> float:
    # Returns z > 0 such that 1 - Phi(z) = q, for 0 < q <= 0.5
    if q == 0.5:
        return 0.0
    # Acklam rational approximation
    if q < 0.02425:
        r = sqrt(-2.0 * log(q))
        z = -(
            ((((-7.784894002430293e-3 * r - 3.223964580411365e-1) * r - 2.400758277161838) * r - 2.549732539343734) * r + 4.374664141464968) * r
            + 2.938163982698783
        ) / (
            (((7.784695709041462e-3 * r + 3.224671290700398e-1) * r + 2.445134137142996) * r + 3.754408661907416) * r + 1.0
        )
    else:
        p = 0.5 - q
        r = p * p
        z = (
            p
            * (
                ((((-3.969683028665376e1 * r + 2.209460984245205e2) * r - 2.759285104469687e2) * r + 1.383577518672690e2) * r - 3.066479806614716e1) * r
                + 2.506628277459239
            )
            / (
                ((((-5.447609879822406e1 * r + 1.615858368580409e2) * r - 1.556989798598866e2) * r + 6.680131188771972e1) * r - 1.328068155288572e1) * r
                + 1.0
            )
        )
    # 1 Halley refinement for full machine precision
    err = 0.5 * erfc(z * INV_SQRT2) - q
    u = -err * SQRT2PI * exp(0.5 * z * z)
    return z - u / (1.0 + 0.5 * z * u)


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


def t_crit_halley(alpha_two: float, nu: float, log_b: float) -> float:
    # Solves P(|T_nu| >= t) = alpha_two (i.e., F_t(t) = 1 - alpha_two / 2)
    if nu < 2.5:
        x0 = (0.5 * alpha_two * nu * exp(log_b)) ** (2.0 / nu)
        x0 = min(max(x0, 1e-12), 0.9999)
        t = sqrt(nu * (1.0 - x0) / x0)
    else:
        z = norm_ppf_upper(0.5 * alpha_two)
        z2 = z * z
        inv_nu = 1.0 / nu
        t = z * (
            1.0
            + inv_nu
            * (
                (z2 + 1.0) * 0.25
                + inv_nu
                * (
                    ((5.0 * z2 + 16.0) * z2 + 3.0) / 96.0
                    + inv_nu
                    * (
                        (((3.0 * z2 + 19.0) * z2 + 17.0) * z2 - 15.0) / 384.0
                        + inv_nu
                        * (
                            ((((79.0 * z2 + 776.0) * z2 + 1482.0) * z2 - 1920.0) * z2 - 945.0)
                            / 92160.0
                        )
                    )
                )
            )
        )
    log_c = -log_b - 0.5 * log(nu)
    lo = 0.0
    hi = float("inf")
    for _ in range(30):
        p = t_pval(t, nu, log_b)
        err = p - alpha_two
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
        r = err / dp
        step = r / (1.0 + 0.5 * r * (nu + 1.0) * t / denom)
        nt = t - step
        if nt <= lo or nt >= hi:
            nt = 0.5 * (lo + hi) if hi < 1e300 else t * 2.0
        if abs(nt - t) <= 1e-14 * (1.0 + abs(t)):
            return nt
        t = nt
    return t


def _stats_adaptive(xs: list[float], n: int) -> tuple[float, float]:
    sx = sum(xs)
    mx = sx / n
    sq = sumprod(xs, xs)
    ss = sq - sx * mx
    if ss <= 1e-6 * sq:
        dx = [x - mx for x in xs]
        ss = sumprod(dx, dx)
    return mx, ss


def solve() -> None:
    rl = sys.stdin.buffer.readline
    hdr = rl().split()
    if not hdr:
        return
    n1 = int(hdr[0])
    n2 = int(hdr[1])
    alpha = float(hdr[2])
    delta_l = float(hdr[3])
    delta_u = float(hdr[4])

    xs = list(map(float, rl().split()))
    ys = list(map(float, rl().split()))

    mx, ss1 = _stats_adaptive(xs, n1)
    my, ss2 = _stats_adaptive(ys, n2)
    d = mx - my

    df1 = n1 - 1
    df2 = n2 - 1
    v1 = ss1 / (df1 * n1)
    v2 = ss2 / (df2 * n2)
    vsum = v1 + v2
    se_w = sqrt(vsum)
    nu_w = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2)

    a = 0.5 * nu_w
    log_b = lgamma(a) + LOG_SQRT_PI - lgamma(a + 0.5)

    t_nhst = d / se_w
    p_nhst = t_pval(t_nhst, nu_w, log_b)

    t_l = (d - delta_l) / se_w
    pl_two = t_pval(t_l, nu_w, log_b)
    p_l = 0.5 * pl_two if t_l >= 0.0 else 1.0 - 0.5 * pl_two

    t_u = (d - delta_u) / se_w
    pu_two = t_pval(t_u, nu_w, log_b)
    p_u = 0.5 * pu_two if t_u <= 0.0 else 1.0 - 0.5 * pu_two

    p_tost = p_l if p_l >= p_u else p_u

    t_star = t_crit_halley(2.0 * alpha, nu_w, log_b)
    hw = t_star * se_w
    ci_l = d - hw
    ci_u = d + hw

    diff = p_nhst < alpha
    equiv = p_tost < alpha
    if equiv and diff:
        cls = "EQUIVALENT_AND_DIFF"
    elif equiv:
        cls = "EQUIVALENT_ONLY"
    elif diff:
        cls = "DIFFERENT_ONLY"
    else:
        cls = "INCONCLUSIVE"

    if abs(t_nhst) < 5e-13:
        t_nhst = 0.0
    if abs(t_l) < 5e-13:
        t_l = 0.0
    if abs(t_u) < 5e-13:
        t_u = 0.0
    if abs(ci_l) < 5e-13:
        ci_l = 0.0
    if abs(ci_u) < 5e-13:
        ci_u = 0.0

    sys.stdout.write(
        f"{t_nhst:.6f} {p_nhst:.6f}\n"
        f"{t_l:.6f} {p_l:.6f} {t_u:.6f} {p_u:.6f} {p_tost:.6f}\n"
        f"{ci_l:.6f} {ci_u:.6f}\n"
        f"{cls}\n"
    )


if __name__ == "__main__":
    solve()
