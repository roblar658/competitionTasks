import sys
from itertools import islice, repeat
from math import erfc, exp, lgamma, log, log1p, pi, sqrt, sumprod
from operator import sub

HALF_LOG_PI = 0.5723649429247001
INV_SQRT2 = 0.7071067811865475
JB_CRIT_05 = 5.9914645471079785  # -2 * ln(0.05)
Z2_CRIT_05 = 3.841458820694124  # z_{0.975}^2 exact lower bound for F(1, df2)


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


def betai_xy(a: float, b: float, x: float, y: float) -> float:
    if x <= 0.0:
        return 0.0
    if y <= 0.0:
        return 1.0
    lx = log1p(-y) if y < 0.5 else log(x)
    ly = log1p(-x) if x < 0.5 else log(y)
    bt = exp(lgamma(a + b) - lgamma(a) - lgamma(b) + a * lx + b * ly)
    if x < (a + 1.0) / (a + b + 2.0):
        return bt * betacf(a, b, x) / a
    return 1.0 - bt * betacf(b, a, y) / b


def t_pval_sq(t2: float, df: float) -> float:
    if t2 <= 0.0:
        return 1.0
    denom = df + t2
    return betai_xy(0.5 * df, 0.5, df / denom, t2 / denom)


def f_pval(f_val: float, df1: float, df2: float) -> float:
    if f_val <= 0.0:
        return 1.0
    d1f = df1 * f_val
    denom = df2 + d1f
    return betai_xy(0.5 * df2, 0.5 * df1, df2 / denom, d1f / denom)


def chi2_sf(x: float, df: int) -> float:
    if x <= 0.0:
        return 1.0
    hx = 0.5 * x
    ex = exp(-hx)
    if df == 2:
        return ex
    if df == 4:
        return (1.0 + hx) * ex
    if df == 3:
        return erfc(sqrt(hx)) + sqrt(2.0 * x / pi) * ex
    if df == 5:
        return erfc(sqrt(hx)) + sqrt(2.0 * x / pi) * (1.0 + x / 3.0) * ex
    # General integer df recurrence
    if df & 1:
        res = erfc(sqrt(hx))
        term = sqrt(2.0 * x / pi) * ex
        res += term
        for k in range(3, df, 2):
            term *= x / k
            res += term
        return res
    res = ex
    term = ex
    for k in range(2, df, 2):
        term *= x / k
        res += term
    return res


def median_sorted(s: list[float]) -> float:
    n = len(s)
    h = n >> 1
    return s[h] if (n & 1) else 0.5 * (s[h - 1] + s[h])


def bf_group_stats(vals: list[float]) -> tuple[int, float, float]:
    # Algebraic sorted Brown-Forsythe stats (n, mean_d, ss_d) without allocating d array
    s = sorted(vals)
    n = len(s)
    h = n >> 1
    med = s[h] if (n & 1) else 0.5 * (s[h - 1] + s[h])
    u = list(map(sub, s, repeat(med)))
    su2 = sumprod(u, u)
    sd = sum(u[n - h :]) - sum(u[:h])
    md = sd / n
    ssd = su2 - sd * md
    if ssd < 0.0:
        ssd = 0.0
    return n, md, ssd


def brown_forsythe_hetero(groups: list[list[float]]) -> bool:
    k = len(groups)
    stats = [bf_group_stats(g) for g in groups]
    N = sum(st[0] for st in stats)
    df1 = k - 1
    df2 = N - k
    ssw = sum(st[2] for st in stats)
    if ssw <= 0.0:
        return len(set(st[1] for st in stats)) > 1
    if k == 2:
        n1, m1, _ = stats[0]
        n2, m2, _ = stats[1]
        dm = m1 - m2
        f_val = (n1 * n2 * df2 * dm * dm) / (N * ssw)
        if f_val <= Z2_CRIT_05:
            return False
        return t_pval_sq(f_val, float(df2)) < 0.05
    gm = sum(st[0] * st[1] for st in stats) / N
    ssb = sum(st[0] * (st[1] - gm) ** 2 for st in stats)
    f_val = (ssb / df1) / (ssw / df2)
    return f_pval(f_val, float(df1), float(df2)) < 0.05


def check_non_normal_and_outlier(r: list[float]) -> tuple[bool, bool]:
    n = len(r)
    rb = sum(r) / n
    z = list(map(sub, r, repeat(rb)))
    z2 = [v * v for v in z]
    mu2 = sum(z2) / n
    mu3 = sumprod(z2, z) / n
    mu4 = sumprod(z2, z2) / n
    skew = mu3 / (mu2 * sqrt(mu2))
    kurt = mu4 / (mu2 * mu2) - 3.0
    jb = (n / 6.0) * (skew * skew + 0.25 * kurt * kurt)
    non_normal = jb > JB_CRIT_05

    rs = sorted(r)
    med = median_sorted(rs)
    devs = [abs(v - med) for v in rs]
    devs.sort()
    mad = median_sorted(devs)
    max_dev = med - rs[0]
    if rs[-1] - med > max_dev:
        max_dev = rs[-1] - med
    if mad <= 0.0:
        outlier = max_dev > 0.0
    else:
        outlier = 0.6745 * max_dev > 3.5 * mad
    return non_normal, outlier


def midranks(vals: list[float]) -> tuple[list[float], float]:
    n = len(vals)
    order = sorted(range(n), key=vals.__getitem__)
    ranks = [0.0] * n
    t_sum = 0.0
    i = 0
    while i < n:
        v = vals[order[i]]
        j = i + 1
        while j < n and vals[order[j]] - v <= 1e-9:
            j += 1
        avg_r = 0.5 * (i + 1 + j)
        for p in range(i, j):
            ranks[order[p]] = avg_r
        m = j - i
        if m > 1:
            t_sum += m * (m * m - 1)
        i = j
    return ranks, t_sum


def mann_whitney_p(x: list[float], y: list[float]) -> float:
    n1 = len(x)
    n2 = len(y)
    N = n1 + n2
    ranks, t_sum = midranks(x + y)
    r1 = sum(ranks[:n1])
    u1 = r1 - 0.5 * n1 * (n1 + 1)
    mu = 0.5 * n1 * n2
    var = (n1 * n2 / 12.0) * (N + 1.0 - t_sum / (N * (N - 1)))
    if var <= 0.0:
        return 1.0
    z = (u1 - mu) / sqrt(var)
    return erfc(abs(z) * INV_SQRT2)


def brunner_munzel_p(x: list[float], y: list[float]) -> float:
    n1 = len(x)
    n2 = len(y)
    N = n1 + n2
    pooled_r, _ = midranks(x + y)
    rx_pool = pooled_r[:n1]
    ry_pool = pooled_r[n1:]
    rx_in, _ = midranks(x)
    ry_in, _ = midranks(y)

    rb1 = sum(rx_pool) / n1
    rb2 = sum(ry_pool) / n2
    c1 = rb1 - 0.5 * (n1 + 1)
    c2 = rb2 - 0.5 * (n2 + 1)
    s1_sq = sum((rp - ri - c1) ** 2 for rp, ri in zip(rx_pool, rx_in)) / (n1 - 1)
    s2_sq = sum((rp - ri - c2) ** 2 for rp, ri in zip(ry_pool, ry_in)) / (n2 - 1)

    v1 = s1_sq / (n1 * n2 * n2)
    v2 = s2_sq / (n2 * n1 * n1)
    v_tot = v1 + v2
    if v_tot <= 0.0:
        return 0.0 if rb1 != rb2 else 1.0
    diff = (rb2 - rb1) / N
    w2 = (diff * diff) / v_tot
    df = (v_tot * v_tot) / (v1 * v1 / (n1 - 1) + v2 * v2 / (n2 - 1))
    return t_pval_sq(w2, df)


def wilcoxon_signed_rank_p(diffs: list[float]) -> float:
    nz = [d for d in diffs if abs(d) > 1e-9]
    m = len(nz)
    if m == 0:
        return 1.0
    abs_d = [abs(d) for d in nz]
    ranks, t_sum = midranks(abs_d)
    w_plus = sum(r for d, r in zip(nz, ranks) if d > 0.0)
    mu = 0.25 * m * (m + 1)
    var = m * (m + 1) * (2 * m + 1) / 24.0 - t_sum / 48.0
    if var <= 0.0:
        return 1.0
    z = (w_plus - mu) / sqrt(var)
    return erfc(abs(z) * INV_SQRT2)


def kruskal_wallis_p(groups: list[list[float]]) -> float:
    k = len(groups)
    pooled: list[float] = []
    for g in groups:
        pooled.extend(g)
    N = len(pooled)
    ranks, t_sum = midranks(pooled)
    pos = 0
    s_term = 0.0
    for g in groups:
        ng = len(g)
        rg = sum(ranks[pos : pos + ng])
        s_term += rg * rg / ng
        pos += ng
    h_raw = (12.0 / (N * (N + 1))) * s_term - 3.0 * (N + 1)
    tie_corr = 1.0 - t_sum / (N * (N * N - 1))
    h_stat = h_raw / tie_corr if tie_corr > 0.0 else h_raw
    return chi2_sf(h_stat, k - 1)


def welch_anova_p(means: list[float], sss: list[float], ns: list[int]) -> float:
    k = len(ns)
    ws = [n * (n - 1) / ss for n, ss in zip(ns, sss)]
    W = sum(ws)
    xw = sumprod(ws, means) / W
    num = sum(w * (m - xw) ** 2 for w, m in zip(ws, means)) / (k - 1)
    lam = sum((1.0 - w / W) ** 2 / (n - 1) for w, n in zip(ws, ns))
    k2m1 = k * k - 1.0
    den = 1.0 + (2.0 * (k - 2) / k2m1) * lam
    f_w = num / den
    df2 = k2m1 / (3.0 * lam)
    return f_pval(f_w, float(k - 1), df2)


def spearman_p(x: list[float], y: list[float]) -> float:
    n = len(x)
    rx, _ = midranks(x)
    ry, _ = midranks(y)
    m = 0.5 * (n + 1)
    dx = list(map(sub, rx, repeat(m)))
    dy = list(map(sub, ry, repeat(m)))
    sxx = sumprod(dx, dx)
    syy = sumprod(dy, dy)
    if sxx <= 0.0 or syy <= 0.0:
        return 1.0
    r = sumprod(dx, dy) / sqrt(sxx * syy)
    r2 = r * r
    if r2 >= 1.0:
        return 0.0
    df = n - 2.0
    return t_pval_sq(r2 * df / (1.0 - r2), df)


def solve() -> None:
    # Strategy 1: Line-by-line readline + C-level math.sumprod + algebraic sorted BF + lazy test evaluation
    readline = sys.stdin.buffer.readline
    hdr = readline().split()
    Q = int(hdr[0])
    alpha = float(hdr[1])
    out: list[str] = []

    for _ in range(Q):
        dline = readline().split()
        design = dline[0]

        if design == b"TWO_INDEP":
            n1 = int(dline[1])
            n2 = int(dline[2])
            x = list(map(float, readline().split()))
            y = list(map(float, readline().split()))
            N = n1 + n2
            df = N - 2.0
            mx = sum(x) / n1
            my = sum(y) / n2
            rx = list(map(sub, x, repeat(mx)))
            ry = list(map(sub, y, repeat(my)))
            ssx = sumprod(rx, rx)
            ssy = sumprod(ry, ry)
            diff = mx - my
            sp2 = (ssx + ssy) / df
            t2_naive = (diff * diff) / (sp2 * (1.0 / n1 + 1.0 / n2))
            p_naive = t_pval_sq(t2_naive, df)

            r = rx + ry
            non_normal, outlier = check_non_normal_and_outlier(r)
            hetero = brown_forsythe_hetero([x, y])
            ac_num = sumprod(islice(rx, n1 - 1), islice(rx, 1, None)) + sumprod(
                islice(ry, n2 - 1), islice(ry, 1, None)
            )
            ac_den = ssx + ssy
            n_pairs = N - 2
            autocorr = ac_num * ac_num * n_pairs > 4.0 * ac_den * ac_den

            if autocorr:
                rho1 = ac_num / ac_den
                fac = (1.0 - rho1) / (1.0 + rho1)
                df_eff = df * fac
                if df_eff < 2.0:
                    df_eff = 2.0
                rec_test = "EFFECTIVE_N_TEST"
                p_valid = t_pval_sq(t2_naive * fac, df_eff)
            elif non_normal or outlier:
                if hetero:
                    rec_test = "BRUNNER_MUNZEL"
                    p_valid = brunner_munzel_p(x, y)
                else:
                    rec_test = "MANN_WHITNEY"
                    p_valid = mann_whitney_p(x, y)
            elif hetero:
                rec_test = "WELCH_T"
                a1 = ssx / (n1 * (n1 - 1))
                a2 = ssy / (n2 * (n2 - 1))
                se2 = a1 + a2
                df_w = (se2 * se2) / (a1 * a1 / (n1 - 1) + a2 * a2 / (n2 - 1))
                p_valid = t_pval_sq((diff * diff) / se2, df_w)
            else:
                rec_test = "STUDENT_T"
                p_valid = p_naive

        elif design == b"PAIRED":
            n = int(dline[1])
            x = list(map(float, readline().split()))
            y = list(map(float, readline().split()))
            d = list(map(sub, x, y))
            df = n - 1.0
            md = sum(d) / n
            r = list(map(sub, d, repeat(md)))
            ssd = sumprod(r, r)
            t2_naive = (md * md * n * df) / ssd
            p_naive = t_pval_sq(t2_naive, df)

            non_normal, outlier = check_non_normal_and_outlier(r)
            hetero = False
            ac_num = sumprod(islice(r, n - 1), islice(r, 1, None))
            ac_den = ssd
            n_pairs = n - 1
            autocorr = ac_num * ac_num * n_pairs > 4.0 * ac_den * ac_den

            if autocorr:
                rho1 = ac_num / ac_den
                fac = (1.0 - rho1) / (1.0 + rho1)
                df_eff = df * fac
                if df_eff < 2.0:
                    df_eff = 2.0
                rec_test = "EFFECTIVE_N_TEST"
                p_valid = t_pval_sq(t2_naive * fac, df_eff)
            elif non_normal or outlier:
                rec_test = "WILCOXON_SIGNED_RANK"
                p_valid = wilcoxon_signed_rank_p(d)
            else:
                rec_test = "PAIRED_T"
                p_valid = p_naive

        elif design == b"K_INDEP":
            k = int(dline[1])
            groups: list[list[float]] = []
            ns: list[int] = []
            means: list[float] = []
            sss: list[float] = []
            r_all: list[float] = []
            ac_num = 0.0
            tot_sum = 0.0
            N = 0
            for _ in range(k):
                ng = int(readline())
                g = list(map(float, readline().split()))
                sg = sum(g)
                mg = sg / ng
                rg = list(map(sub, g, repeat(mg)))
                ssg = sumprod(rg, rg)
                ac_num += sumprod(islice(rg, ng - 1), islice(rg, 1, None))
                groups.append(g)
                ns.append(ng)
                means.append(mg)
                sss.append(ssg)
                r_all.extend(rg)
                tot_sum += sg
                N += ng

            gm = tot_sum / N
            ssb = sum(ng * (mg - gm) ** 2 for ng, mg in zip(ns, means))
            ssw = sum(sss)
            df1 = k - 1.0
            df2 = N - k + 0.0
            f_naive = (ssb / df1) / (ssw / df2)
            p_naive = f_pval(f_naive, df1, df2)

            non_normal, outlier = check_non_normal_and_outlier(r_all)
            hetero = brown_forsythe_hetero(groups)
            n_pairs = N - k
            autocorr = ac_num * ac_num * n_pairs > 4.0 * ssw * ssw

            if autocorr:
                rho1 = ac_num / ssw
                fac = (1.0 - rho1) / (1.0 + rho1)
                df2_eff = df2 * fac
                if df2_eff < 2.0:
                    df2_eff = 2.0
                rec_test = "EFFECTIVE_N_TEST"
                p_valid = f_pval(f_naive * fac, df1, df2_eff)
            elif non_normal or outlier:
                rec_test = "KRUSKAL_WALLIS"
                p_valid = kruskal_wallis_p(groups)
            elif hetero:
                rec_test = "WELCH_ANOVA"
                p_valid = welch_anova_p(means, sss, ns)
            else:
                rec_test = "ONEWAY_ANOVA"
                p_valid = p_naive

        else:  # b"CORR"
            n = int(dline[1])
            x = list(map(float, readline().split()))
            y = list(map(float, readline().split()))
            df = n - 2.0
            mx = sum(x) / n
            my = sum(y) / n
            dx = list(map(sub, x, repeat(mx)))
            dy = list(map(sub, y, repeat(my)))
            sxx = sumprod(dx, dx)
            syy = sumprod(dy, dy)
            sxy = sumprod(dx, dy)
            rp = sxy / sqrt(sxx * syy)
            rp2 = rp * rp
            if rp2 >= 1.0:
                t2_naive = 1e300
                p_naive = 0.0
            else:
                t2_naive = rp2 * df / (1.0 - rp2)
                p_naive = t_pval_sq(t2_naive, df)

            b1 = sxy / sxx
            r = [dyi - b1 * dxi for dxi, dyi in zip(dx, dy)]
            non_normal, outlier = check_non_normal_and_outlier(r)

            order_x = sorted(range(n), key=x.__getitem__)
            half = n >> 1
            r_lo = [r[i] for i in order_x[:half]]
            r_hi = [r[i] for i in order_x[half:]]
            hetero = brown_forsythe_hetero([r_lo, r_hi])

            ac_num = sumprod(islice(r, n - 1), islice(r, 1, None))
            ac_den = sumprod(r, r)
            n_pairs = n - 1
            autocorr = ac_num * ac_num * n_pairs > 4.0 * ac_den * ac_den

            if autocorr:
                rho1 = ac_num / ac_den
                fac = (1.0 - rho1) / (1.0 + rho1)
                df_eff = df * fac
                if df_eff < 2.0:
                    df_eff = 2.0
                rec_test = "EFFECTIVE_N_TEST"
                p_valid = t_pval_sq(t2_naive * fac, df_eff)
            elif non_normal or outlier or hetero:
                rec_test = "SPEARMAN_RHO"
                p_valid = spearman_p(x, y)
            else:
                rec_test = "PEARSON_R"
                p_valid = p_naive

        flags = []
        if non_normal:
            flags.append("NON_NORMAL")
        if hetero:
            flags.append("HETERO")
        if outlier:
            flags.append("OUTLIER")
        if autocorr:
            flags.append("AUTOCORR")
        flag_str = ",".join(flags) if flags else "NONE"
        flipped = 1 if (p_naive < alpha) != (p_valid < alpha) else 0
        out.append(f"{flag_str} {rec_test} {p_naive:.6f} {p_valid:.6f} {flipped}\n")

    sys.stdout.write("".join(out))


if __name__ == "__main__":
    solve()
