import sys
from bisect import bisect_left, bisect_right
from itertools import repeat
from math import sqrt, sumprod


def solve():
    toks = sys.stdin.buffer.read().split()
    n1 = int(toks[0])
    n2 = int(toks[1])
    q = int(toks[2])
    t_crit = float(toks[3])

    x0 = int(toks[4])
    idx_y = 4 + n1
    idx_m = idx_y + n2
    x_rest = list(map(int, toks[5:idx_y]))
    y = list(map(int, toks[idx_y:idx_m]))
    ms = list(map(int, toks[idx_m : idx_m + q]))

    mr = n1 - 1
    sum_r = sum(x_rest)
    sum_y = sum(y)
    xr_bar = sum_r / mr
    y_bar = sum_y / n2

    # Exact arbitrary-precision integer sum of squares via C math.sumprod
    ss_r = (mr * sumprod(x_rest, x_rest) - sum_r * sum_r) / mr
    ss_y = (n2 * sumprod(y, y) - sum_y * sum_y) / n2
    ss0 = ss_r + ss_y

    df = n1 + n2 - 2
    tot_n = n1 + n2
    c1 = (df * n2) / (n1 * tot_n)
    c2 = mr / n1
    scale = sqrt(c1)
    n1_d0 = n1 * (xr_bar - y_bar)

    d0_clean = x0 - xr_bar
    t_clean = scale * (n1_d0 + d0_clean) / sqrt(ss0 + c2 * d0_clean * d0_clean)

    t_crit_sq = t_crit * t_crit
    t_inf_sq = (df * n2) / (mr * tot_n)
    if t_crit_sq > t_inf_sq:
        a_coef = c2 * t_crit_sq - c1
        h = c1 * n1_d0
        c_coef = t_crit_sq * ss0 - c1 * n1_d0 * n1_d0
        disc = h * h - a_coef * c_coef
        sdisc = sqrt(disc if disc > 0.0 else 0.0)
        if h >= 0.0:
            delta_star = (h + sdisc) / a_coef
        else:
            delta_star = -c_coef / (-h + sdisc)
        m_star_str = f"{xr_bar + delta_star:.4f}"
    else:
        m_star_str = "NONE"

    y.sort()
    rep_y = repeat(y)
    u_rest = sum(map(bisect_left, rep_y, x_rest)) + sum(map(bisect_right, rep_y, x_rest))
    u_clean = u_rest + bisect_left(y, x0) + bisect_right(y, x0)

    out = [None] * (q + 2)
    out[0] = f"{t_clean + 0.0:.4f} {u_clean} {m_star_str}"

    flipped = 0
    inv_u = 0
    bl_m = map(bisect_left, rep_y, ms)
    br_m = map(bisect_right, rep_y, ms)
    for i, (mq, lo, hi) in enumerate(zip(ms, bl_m, br_m), 1):
        delta = mq - xr_bar
        t_q = scale * (n1_d0 + delta) / sqrt(ss0 + c2 * delta * delta)
        u_q = u_rest + lo + hi
        if u_q == u_clean:
            inv_u += 1
        if t_q > t_crit or t_q < -t_crit:
            out[i] = f"{t_q + 0.0:.4f} {u_q} REJECT"
        else:
            flipped += 1
            out[i] = f"{t_q + 0.0:.4f} {u_q} KEEP"

    out[q + 1] = f"{flipped} {inv_u}\n"
    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    solve()
