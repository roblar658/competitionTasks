import sys
from math import erfc, exp, expm1, lgamma, log, log1p, pi, sqrt

INV_SQRT2 = 0.7071067811865475244
SQRT_2_PI = 0.79788456080286535588
HALF_PI = 0.5 * pi
HALF_LOG_PI = 0.5 * log(pi)


def norm_inv_tail(q):
    if q < 0.02425:
        r = sqrt(-2.0 * log(q))
        z = -(
            (
                (
                    (
                        (-7.784894002430293e-3 * r - 3.223964580411365e-1) * r
                        - 2.400758277161838
                    )
                    * r
                    - 2.549732539343734
                )
                * r
                + 4.374664141464968
            )
            * r
            + 2.938163982698783
        ) / (
            (
                (
                    (7.784695709041462e-3 * r + 3.224671290700398e-1) * r
                    + 2.445134137142996
                )
                * r
                + 3.754408661907416
            )
            * r
            + 1.0
        )
    else:
        r = 0.5 - q
        s = r * r
        z = (
            (
                (
                    (
                        (
                            (-3.969683028665376e1 * s + 2.209460984245205e2) * s
                            - 2.759285104469687e2
                        )
                        * s
                        + 1.383577518672690e2
                    )
                    * s
                    - 3.066479806614716e1
                )
                * s
                + 2.506628277459239
            )
            * r
            / (
                (
                    (
                        (
                            (-5.447609879822406e1 * s + 1.615858368580409e2) * s
                            - 1.556989798598866e2
                        )
                        * s
                        + 6.680131188771972e1
                    )
                    * s
                    - 1.328068155288572e1
                )
                * s
                + 1.0
            )
        )
    err = erfc(z * INV_SQRT2) - 2.0 * q
    u = err / (-SQRT_2_PI * exp(-0.5 * z * z))
    return z - u / (1.0 + 0.5 * z * u)


def betacf(a, b, x):
    qab = a + b
    qap = a + 1.0
    qam = a - 1.0
    c = 1.0
    d = 1.0 - qab * x / qap
    if -1e-30 < d < 1e-30:
        d = 1e-30
    d = 1.0 / d
    h = d
    for m in range(1, 200):
        m2 = 2 * m
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d
        if -1e-30 < d < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if -1e-30 < c < 1e-30:
            c = 1e-30
        d = 1.0 / d
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d
        if -1e-30 < d < 1e-30:
            d = 1e-30
        c = 1.0 + aa / c
        if -1e-30 < c < 1e-30:
            c = 1e-30
        d = 1.0 / d
        delta = d * c
        h *= delta
        if -1e-14 < delta - 1.0 < 1e-14:
            return h
    return h


def t_pval_betai_bt(df, t):
    t2 = t * t
    a = 0.5 * df
    denom = df + t2
    x = df / denom
    omx = t2 / denom
    if a >= 30.0:
        ia = 1.0 / a
        ia2 = ia * ia
        lgr = 0.5 * log(a) - 0.125 * ia + (1.0 / 192.0) * ia * ia2 - (1.0 / 640.0) * ia * ia2 * ia2
    else:
        lgr = lgamma(a + 0.5) - lgamma(a)
    bt = exp(lgr - HALF_LOG_PI - a * log1p(t2 / df) + 0.5 * log(omx))
    if x < (a + 1.0) / (a + 2.5):
        return bt * betacf(a, 0.5, x) / a, bt
    return 1.0 - bt * betacf(0.5, a, omx) * 2.0, bt


def t_pval_fast(df, t):
    if t <= 0.0:
        return 1.0
    if df >= 35.0:
        a = df - 0.5
        b = 48.0 * a * a
        z2 = a * log1p((t * t) / df)
        z = sqrt(z2)
        y = (
            (
                ((((-0.4 * z2 - 3.3) * z2 - 24.0) * z2 - 85.5) / (0.8 * z2 * z2 + 100.0 + b) + z2 + 3.0)
                / b
            )
            + 1.0
        ) * z
        return erfc(y * INV_SQRT2)
    p, _ = t_pval_betai_bt(df, t)
    return p


def solve():
    data = sys.stdin.buffer.read().split()
    q = int(data[0])

    z_cache = {}
    tc_cache = {}

    def get_t_crit(df, alpha):
        key = (df, alpha)
        res = tc_cache.get(key)
        if res is not None:
            return res
        if df == 2:
            res = sqrt(2.0 / (alpha * (2.0 - alpha)) - 2.0)
            tc_cache[key] = res
            return res

        # Hill 396 starter (exact to <6e-12 for df >= 50 with expm1!)
        a = 1.0 / (df - 0.5)
        b = 48.0 / (a * a)
        c = ((20700.0 * a / b - 98.0) * a - 16.0) * a + 96.36
        d = ((94.5 / (b + c) - 3.0) / b + 1.0) * sqrt(a * HALF_PI) * df
        x = d * alpha
        y = x ** (2.0 / df)
        if y > 0.05 + a:
            z = z_cache.get(alpha)
            if z is None:
                z = norm_inv_tail(0.5 * alpha)
                z_cache[alpha] = z
            y = z * z
            if df < 5:
                c += 0.3 * (df - 4.5) * (z + 0.6)
            c = (((0.05 * d * z - 5.0) * z - 7.0) * z - 2.0) * z + b + c
            y = (((((0.4 * y + 6.3) * y + 36.0) * y + 94.5) / c - y - 3.0) / b + 1.0) * z
            y = expm1(a * y * y)
        else:
            y = (
                (1.0 / (((df + 6.0) / (df * y) - 0.089 * d - 0.822) * (df + 2.0) * 3.0) + 0.5 / (df + 4.0))
                * y
                - 1.0
            ) * (df + 1.0) / (df + 2.0) + 1.0 / y
        t = sqrt(df * y)

        if df < 50:
            # 1-2 safeguarded Halley steps using free derivative F'(t) = -2*bt/t
            lo = 0.0
            hi = 1e300
            for _ in range(8):
                pt, bt = t_pval_betai_bt(df, t)
                err = pt - alpha
                if -1e-13 * alpha < err < 1e-13 * alpha:
                    break
                if err > 0.0:
                    lo = t
                else:
                    hi = t
                u = err * t / (-2.0 * bt)
                dt = u / (1.0 + 0.5 * (df + 1.0) * t * u / (df + t * t))
                t_new = t - dt
                if not (lo < t_new < hi):
                    t_new = 0.5 * (lo + hi) if hi < 1e200 else t * 2.0
                if abs(t_new - t) <= 1e-13 * t:
                    t = t_new
                    break
                t = t_new

        tc_cache[key] = t
        return t

    out = [None] * q
    idx = 1
    for i in range(q):
        n1 = int(data[idx])
        n2 = int(data[idx + 1])
        s1 = float(data[idx + 2])
        s2 = float(data[idx + 3])
        alpha = float(data[idx + 4])
        idx += 5

        nu1 = n1 - 1
        nu2 = n2 - 1
        nup = nu1 + nu2

        inv_s = 1.0 / (s1 + s2)
        r1 = s1 * inv_s
        r2 = s2 * inv_s
        w_sum = nu1 * r1 + nu2 * r2
        nu_eff = (w_sum * w_sum) / (nu1 * r1 * r1 + nu2 * r2 * r2)

        if s1 == s2:
            c = 1.0
            alpha_act = alpha
        else:
            if n1 == n2:
                c = 1.0
            else:
                c = sqrt((nup * (r1 * n2 + r2 * n1)) / (w_sum * (n1 + n2)))
            t_crit = get_t_crit(nup, alpha)
            alpha_act = t_pval_fast(nu_eff, t_crit / c)

        if alpha_act > 1.2 * alpha:
            cls = "ANTI_CONSERVATIVE"
        elif alpha_act < 0.8 * alpha:
            cls = "CONSERVATIVE"
        else:
            cls = "NOMINAL"

        out[i] = f"{c:.6f} {nu_eff:.6f} {alpha_act:.6f} {cls}"

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
