import sys
from math import exp, lgamma, log, log1p, sumprod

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


def solve() -> None:
    # Strategy 3: Unshifted direct sumprod(x, x) (zero temp list u!) + sorted median + algebraic d sums + cancellation guard
    tok = sys.stdin.buffer.read().split()
    K = int(tok[0])
    alpha = float(tok[1])
    alpha_lev = float(tok[2])
    pos = 3

    rej_A = rej_B = rej_C = switched = 0
    dis_AB = dis_BC = dis_AC = 0
    sum_pA = sum_pB = sum_pC = 0.0
    max_diff_BC = 0.0

    for _ in range(K):
        n1 = int(tok[pos])
        n2 = int(tok[pos + 1])
        pos += 2
        x = list(map(float, tok[pos : pos + n1]))
        pos += n1
        y = list(map(float, tok[pos : pos + n2]))
        pos += n2

        x.sort()
        y.sort()

        h1 = n1 >> 1
        lo1 = sum(x[:h1])
        hi1 = sum(x[n1 - h1 :])
        if n1 & 1:
            med1 = x[h1]
            sx1 = lo1 + hi1 + med1
        else:
            med1 = 0.5 * (x[h1 - 1] + x[h1])
            sx1 = lo1 + hi1
        mean1 = sx1 / n1
        s2x1 = sumprod(x, x)
        ss1 = s2x1 - sx1 * mean1
        if ss1 <= 1e-6 * s2x1:
            ss1 = sum((v - mean1) ** 2 for v in x)
        sd1 = hi1 - lo1
        md1 = sd1 / n1
        dm1 = mean1 - med1
        ssd1 = ss1 + n1 * dm1 * dm1 - sd1 * md1
        if ssd1 < 0.0:
            ssd1 = 0.0

        h2 = n2 >> 1
        lo2 = sum(y[:h2])
        hi2 = sum(y[n2 - h2 :])
        if n2 & 1:
            med2 = y[h2]
            sx2 = lo2 + hi2 + med2
        else:
            med2 = 0.5 * (y[h2 - 1] + y[h2])
            sx2 = lo2 + hi2
        mean2 = sx2 / n2
        s2x2 = sumprod(y, y)
        ss2 = s2x2 - sx2 * mean2
        if ss2 <= 1e-6 * s2x2:
            ss2 = sum((v - mean2) ** 2 for v in y)
        sd2 = hi2 - lo2
        md2 = sd2 / n2
        dm2 = mean2 - med2
        ssd2 = ss2 + n2 * dm2 * dm2 - sd2 * md2
        if ssd2 < 0.0:
            ssd2 = 0.0

        df_pool = n1 + n2 - 2
        diff = mean1 - mean2
        diff2 = diff * diff

        sp2 = (ss1 + ss2) / df_pool
        pA = t_pval_sq(diff2 / (sp2 * (1.0 / n1 + 1.0 / n2)), float(df_pool))

        a1 = ss1 / (n1 * (n1 - 1))
        a2 = ss2 / (n2 * (n2 - 1))
        se2C = a1 + a2
        dfC = (se2C * se2C) / (a1 * a1 / (n1 - 1) + a2 * a2 / (n2 - 1))
        pC = t_pval_sq(diff2 / se2C, dfC)

        den_bf = ssd1 + ssd2
        if den_bf <= 0.0:
            sw = md1 != md2
        else:
            dmd = md1 - md2
            f_bf = (n1 * n2 * df_pool * dmd * dmd) / ((n1 + n2) * den_bf)
            sw = t_pval_sq(f_bf, float(df_pool)) < alpha_lev

        if sw:
            pB = pC
            switched += 1
        else:
            pB = pA

        rA = pA < alpha
        rB = pB < alpha
        rC = pC < alpha
        rej_A += rA
        rej_B += rB
        rej_C += rC
        dis_AB += rA != rB
        dis_BC += rB != rC
        dis_AC += rA != rC
        sum_pA += pA
        sum_pB += pB
        sum_pC += pC
        dBC = abs(pB - pC)
        if dBC > max_diff_BC:
            max_diff_BC = dBC

    invK = 1.0 / K
    sys.stdout.write(
        f"{rej_A} {rej_B} {rej_C} {switched} {dis_AB} {dis_BC} {dis_AC}\n"
        f"{sum_pA * invK:.6f} {sum_pB * invK:.6f} {sum_pC * invK:.6f} {max_diff_BC:.6f}\n"
    )


if __name__ == "__main__":
    solve()
