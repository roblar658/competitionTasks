import sys
from math import erf, erfc, exp, log, pi, sqrt, sumprod

INV_SQRT2 = 1.0 / sqrt(2.0)
INV_SQRT2PI = 1.0 / sqrt(2.0 * pi)
SQRT2PI = sqrt(2.0 * pi)
SQRT_K = (0.0, 1.0, sqrt(2.0), sqrt(3.0), 2.0, sqrt(5.0))
SQRT_KK1 = (0.0, 0.0, sqrt(2.0), sqrt(6.0), sqrt(12.0), sqrt(20.0))

# 16-point Gauss-Legendre nodes & weights on [0, 1] (~1e-11 worst-case accuracy at K=5, alpha=0.001)
GL16_X = (
    0.0052995325041750307, 0.0277124884633837, 0.067184398806084122,
    0.1222977958224985, 0.19106187779867811, 0.27099161117138632,
    0.35919822461037054, 0.45249374508118129, 0.54750625491881877,
    0.64080177538962946, 0.72900838882861363, 0.80893812220132189,
    0.87770220417750155, 0.93281560119391593, 0.9722875115366163,
    0.99470046749582497,
)
GL16_W = (
    0.013576229705877029, 0.031126761969323888, 0.047579255841246448,
    0.062314485627766973, 0.07479799440828841, 0.084578259697501282,
    0.091301707522461806, 0.094725305227534237, 0.094725305227534237,
    0.091301707522461806, 0.084578259697501282, 0.07479799440828841,
    0.062314485627766973, 0.047579255841246448, 0.031126761969323888,
    0.013576229705877029,
)
GL16_X2 = tuple(-0.5 * t * t for t in GL16_X)
GL16_TT = tuple(tuple(ti * tj for tj in GL16_X) for ti in GL16_X)
N_GL = 16


def norm_ppf_upper(q: float) -> float:
    if q == 0.5:
        return 0.0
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
    err = 0.5 * erfc(z * INV_SQRT2) - q
    u = -err * SQRT2PI * exp(0.5 * z * z)
    return z - u / (1.0 + 0.5 * z * u)


def alpha_pocock(k_looks: int, c: float) -> float:
    # Half-interval symmetric GL16 exploiting symmetry of s_i * u_j = (a_k * a_{k-1}) * t_i * t_j!
    # Only upper triangle (136 exp() calls per stage instead of 324)!
    if k_looks == 1:
        return erfc(c * INV_SQRT2)
    c2 = c * c
    es_prev = [exp(c2 * x2) for x2 in GL16_X2]
    f = [INV_SQRT2PI * e for e in es_prev]
    a_prev = c
    n = N_GL

    for k in range(2, k_looks):
        ak = SQRT_K[k] * c
        scale = a_prev * INV_SQRT2PI
        eu = [f[j] * GL16_W[j] * scale * es_prev[j] for j in range(n)]
        coef = SQRT_KK1[k] * c2
        acc = [0.0] * n
        for i in range(n):
            row = GL16_TT[i]
            eui = eu[i]
            ed = exp(coef * row[i])
            ai = eui * (ed + 1.0 / ed)
            for j in range(i + 1, n):
                e = exp(coef * row[j])
                ch = e + 1.0 / e
                ai += eu[j] * ch
                acc[j] += eui * ch
            acc[i] += ai
        ak2 = k * c2
        es_prev = [exp(ak2 * x2) for x2 in GL16_X2]
        f = [acc[i] * es_prev[i] for i in range(n)]
        a_prev = ak

    a_last = SQRT_K[k_looks] * c
    p_cont = 0.0
    for i in range(n):
        uu = a_prev * GL16_X[i]
        p_cont += GL16_W[i] * f[i] * (erf((a_last - uu) * INV_SQRT2) + erf((a_last + uu) * INV_SQRT2))
    return 1.0 - a_prev * p_cont


def alpha_obf(k_looks: int, c: float) -> float:
    # OBF has constant a_k = c * sqrt(K) = A across all looks:
    # build ONE symmetric kernel matrix (136 exp calls) and multiply via C math.sumprod!
    A = SQRT_K[k_looks] * c
    if k_looks == 1:
        return erfc(A * INV_SQRT2)
    A2 = A * A
    es = [exp(A2 * x2) for x2 in GL16_X2]
    f = [INV_SQRT2PI * e for e in es]
    n = N_GL

    if k_looks >= 3:
        K = [[0.0] * n for _ in range(n)]
        for i in range(n):
            row_tt = GL16_TT[i]
            ci = INV_SQRT2PI * es[i]
            row_k = K[i]
            ed = exp(A2 * row_tt[i])
            row_k[i] = ci * es[i] * (ed + 1.0 / ed)
            for j in range(i + 1, n):
                e = exp(A2 * row_tt[j])
                val = ci * es[j] * (e + 1.0 / e)
                row_k[j] = val
                K[j][i] = val
        w_scaled = [A * w for w in GL16_W]
        for _ in range(k_looks - 2):
            fw = [f[j] * w_scaled[j] for j in range(n)]
            f = [sumprod(row, fw) for row in K]

    p_cont = 0.0
    for i in range(n):
        uu = A * GL16_X[i]
        p_cont += GL16_W[i] * f[i] * (erf((A - uu) * INV_SQRT2) + erf((A + uu) * INV_SQRT2))
    return 1.0 - A * p_cont


def solve_boundary(eval_fn, k_looks: int, alpha: float, c0: float, a0: float, c1: float, lo: float, hi: float) -> float:
    log_target = log(alpha)
    x0 = c0 * c0
    y0 = log(a0) - log_target
    if y0 > 0.0:
        if c0 > lo:
            lo = c0
    else:
        if c0 < hi:
            hi = c0
    if abs(y0) <= 1e-10:
        return c0

    a1 = eval_fn(k_looks, c1)
    x1 = c1 * c1
    y1 = log(a1) - log_target
    if y1 > 0.0:
        if c1 > lo:
            lo = c1
    else:
        if c1 < hi:
            hi = c1

    for _ in range(20):
        if abs(y1) <= 1e-9 or hi - lo <= 1e-9:
            return c1
        dy = y1 - y0
        if abs(dy) > 1e-18:
            xn = x1 - y1 * (x1 - x0) / dy
            cn = sqrt(xn) if xn > 0.0 else 0.5 * (lo + hi)
        else:
            cn = 0.5 * (lo + hi)
        if cn <= lo + 1e-12 * (hi - lo) or cn >= hi - 1e-12 * (hi - lo):
            cn = 0.5 * (lo + hi)
        an = eval_fn(k_looks, cn)
        yn = log(an) - log_target
        if yn > 0.0:
            lo = cn
        else:
            hi = cn
        x0, y0 = x1, y1
        c1, x1, y1 = cn, cn * cn, yn
    return 0.5 * (lo + hi)


def solve() -> None:
    tok = sys.stdin.buffer.read().split()
    if not tok:
        return
    q_cnt = int(tok[0])
    idx = 1
    out = []
    memo: dict = {}

    for _ in range(q_cnt):
        k_looks = int(tok[idx])
        alpha = float(tok[idx + 1])
        idx += 2
        zs = [float(tok[idx + j]) for j in range(k_looks)]
        idx += k_looks

        key = (k_looks, alpha)
        cached = memo.get(key)
        if cached is None:
            z_naive = norm_ppf_upper(0.5 * alpha)
            if k_looks == 1:
                a_naive = alpha
                c_p = z_naive
                c_obf = z_naive
            else:
                z_bonf = norm_ppf_upper(0.5 * alpha / k_looks)
                a_naive = alpha_pocock(k_looks, z_naive)
                c1_p = norm_ppf_upper(0.5 * alpha / (1.0 + 0.58 * (k_looks - 1)))
                c_p = solve_boundary(alpha_pocock, k_looks, alpha, z_naive, a_naive, c1_p, z_naive, z_bonf)

                c0_obf = z_naive * (1.0 + 0.008 * (k_looks - 1))
                a0_obf = alpha_obf(k_looks, c0_obf)
                c1_obf = z_naive * (1.0 + 0.013 * (k_looks - 1))
                c_obf = solve_boundary(alpha_obf, k_looks, alpha, c0_obf, a0_obf, c1_obf, z_naive, z_bonf)
            memo[key] = (z_naive, a_naive, c_p, c_obf)
        else:
            z_naive, a_naive, c_p, c_obf = cached

        s_naive = 0
        s_p = 0
        s_obf = 0
        sqrt_K = SQRT_K[k_looks]
        for j in range(k_looks):
            az = abs(zs[j])
            k1 = j + 1
            if s_naive == 0 and az >= z_naive:
                s_naive = k1
            if s_p == 0 and az >= c_p:
                s_p = k1
            if s_obf == 0 and az >= c_obf * (sqrt_K / SQRT_K[k1]):
                s_obf = k1

        out.append(f"{a_naive:.6f} {c_p:.6f} {c_obf:.6f} {s_naive} {s_p} {s_obf}\n")

    sys.stdout.write("".join(out))


if __name__ == "__main__":
    solve()
