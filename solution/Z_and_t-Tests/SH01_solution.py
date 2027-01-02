import sys
from math import ceil, erfc, exp, lgamma, log, log1p, pi, sqrt

LOG_SQRT_PI = 0.5 * log(pi)
SQRT2PI = sqrt(2.0 * pi)
INV_SQRT2 = 1.0 / sqrt(2.0)
LOG2 = log(2.0)

GL40 = (
    (0.00088114514472037442, 0.0022606385492665495),
    (0.0046368806502715132, 0.0052491422655764524),
    (0.01137002500811285, 0.0082105291909539378),
    (0.021041590393104159, 0.011122924597083444),
    (0.03359359586066174, 0.013968503490011684),
    (0.048950596515562828, 0.016730097641273933),
    (0.067020248393870219, 0.019391083987236057),
    (0.08769388458334415, 0.021935454092836666),
    (0.11084717428674029, 0.024347903817536105),
    (0.13634087240503645, 0.026613923491968394),
    (0.16402165769291022, 0.028719884549695786),
    (0.19372305516600991, 0.030653121246464445),
    (0.22526643745243591, 0.032402006728300542),
    (0.25846209915691065, 0.033956022907616963),
    (0.29311039781419751, 0.035305823695643404),
    (0.32900295458712076, 0.036443291197902038),
    (0.36592390749637316, 0.037361584528984165),
    (0.40365120964931445, 0.038055180950313086),
    (0.44195796466237242, 0.038519909082124),
    (0.48061379124697456, 0.038752973989212403),
    (0.51938620875302544, 0.038752973989212403),
    (0.55804203533762764, 0.038519909082124),
    (0.59634879035068555, 0.038055180950313086),
    (0.63407609250362684, 0.037361584528984165),
    (0.6709970454128793, 0.036443291197902038),
    (0.70688960218580243, 0.035305823695643404),
    (0.74153790084308935, 0.033956022907616963),
    (0.77473356254756409, 0.032402006728300542),
    (0.80627694483399015, 0.030653121246464445),
    (0.83597834230708978, 0.028719884549695786),
    (0.86365912759496355, 0.026613923491968394),
    (0.88915282571325971, 0.024347903817536105),
    (0.91230611541665585, 0.021935454092836666),
    (0.93297975160612978, 0.019391083987236057),
    (0.95104940348443723, 0.016730097641273933),
    (0.96640640413933832, 0.013968503490011684),
    (0.97895840960689584, 0.011122924597083444),
    (0.98862997499188721, 0.0082105291909539378),
    (0.99536311934972854, 0.0052491422655764524),
    (0.99911885485527963, 0.0022606385492665495),
)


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


def _t_crit(nu: int, alpha_two: float, z: float) -> float:
    if nu == 2:
        return (1.0 - alpha_two) * sqrt(2.0 / (alpha_two * (2.0 - alpha_two)))
    fnu = float(nu)
    a = 0.5 * fnu
    log_b = lgamma(a) + LOG_SQRT_PI - lgamma(a + 0.5)
    z2 = z * z
    inv = 1.0 / fnu
    t = z * (
        1.0
        + inv
        * (
            (z2 + 1.0) * 0.25
            + inv
            * (
                ((5.0 * z2 + 16.0) * z2 + 3.0) / 96.0
                + inv * ((((3.0 * z2 + 19.0) * z2 + 17.0) * z2 - 15.0) / 384.0)
            )
        )
    )
    log_c = -log_b - 0.5 * log(fnu)
    lo = z
    hi = float("inf")
    for _ in range(25):
        t2 = t * t
        denom = fnu + t2
        x = fnu / denom
        y = t2 / denom
        lx = log1p(-y) if y < 0.5 else log(x)
        ly = log1p(-x) if x < 0.5 else log(y)
        bt = exp(a * lx + 0.5 * ly - log_b)
        p = bt * _betacf(a, 0.5, x) / a if x < (a + 1.0) / (a + 2.5) else 1.0 - bt * _betacf(0.5, a, y) * 2.0
        err = p - alpha_two
        if err > 0.0:
            lo = t
        else:
            hi = t
        if abs(err) <= 1e-15:
            break
        dp = -2.0 * exp(log_c + 0.5 * (fnu + 1.0) * lx)
        r = err / dp
        nt = t - r / (1.0 + 0.5 * r * (fnu + 1.0) * t / denom)
        if nt <= lo or nt >= hi:
            nt = 0.5 * (lo + hi) if hi < 1e300 else t * 1.5
        if abs(nt - t) <= 1e-14 * (1.0 + t):
            return nt
        t = nt
    return t


def power_gl_mixture(n: int, d: float, alpha_two: float, side: int, z_a: float, c_cache: dict, r_cache: dict) -> float:
    # O(1) 40-point Gauss-Legendre normal-chi mixture quadrature:
    # Power = E_R[Phi(delta - c*R) (+ Phi(-delta - c*R) if side==2)]
    nu = 2 * n - 2
    key = (nu, alpha_two)
    c = c_cache.get(key)
    if c is None:
        c = _t_crit(nu, alpha_two, z_a)
        c_cache[key] = c

    nodes = r_cache.get(n)
    if nodes is None:
        a = float(n - 1)
        m2a1 = 2.0 * a - 1.0
        r0 = sqrt(m2a1 / (2.0 * a))
        sig = 0.5 / sqrt(a)
        rlo = r0 - 9.0 * sig
        if rlo < 0.0:
            rlo = 0.0
        rhi = r0 + 10.0 * sig
        span = rhi - rlo
        log_f0 = LOG2 + a * log(a) - lgamma(a) + m2a1 * log(r0) - a * r0 * r0
        inv_r0 = 1.0 / r0
        nodes = []
        for t, w in GL40:
            r = rlo + span * t
            dr = r - r0
            # Stable log density relative to mode r0
            lfr = log_f0 + m2a1 * log1p(dr * inv_r0) - a * dr * (r + r0)
            if lfr > -700.0:
                nodes.append((r, 0.5 * span * w * exp(lfr)))
        r_cache[n] = nodes

    delta = d * sqrt(0.5 * n)
    c_s2 = c * INV_SQRT2
    d_s2 = delta * INV_SQRT2
    tot = 0.0
    if side == 2:
        for r, wr in nodes:
            cr = c_s2 * r
            tot += wr * (erfc(cr - d_s2) + erfc(cr + d_s2))
    else:
        for r, wr in nodes:
            tot += wr * erfc(c_s2 * r - d_s2)
    return tot


def solve() -> None:
    tok = sys.stdin.buffer.read().split()
    if not tok:
        return
    q_cnt = int(tok[0])
    out = []
    c_cache: dict = {}
    r_cache: dict = {}
    idx = 1
    for _ in range(q_cnt):
        d = float(tok[idx])
        alpha = float(tok[idx + 1])
        target = float(tok[idx + 2])
        side = int(tok[idx + 3])
        idx += 4

        z_a = norm_ppf_upper(alpha / side)
        z_b = norm_ppf_upper(1.0 - target)
        n_z = max(2, ceil(2.0 * (z_a + z_b) ** 2 / (d * d)))
        alpha_two = alpha if side == 2 else 2.0 * alpha

        p_nz = power_gl_mixture(n_z, d, alpha_two, side, z_a, c_cache, r_cache)

        if p_nz >= target:
            n_star = n_z
            p_star = p_nz
            while n_star > 2:
                pn = power_gl_mixture(n_star - 1, d, alpha_two, side, z_a, c_cache, r_cache)
                if pn >= target:
                    n_star -= 1
                    p_star = pn
                else:
                    break
        else:
            lo = n_z
            step = max(1, int(round(0.25 * z_a * z_a)))
            hi = min(2000, lo + step)
            p_hi = power_gl_mixture(hi, d, alpha_two, side, z_a, c_cache, r_cache)
            while p_hi < target:
                lo = hi
                step *= 2
                hi = min(2000, lo + step)
                p_hi = power_gl_mixture(hi, d, alpha_two, side, z_a, c_cache, r_cache)
            while hi - lo > 1:
                mid = (lo + hi) >> 1
                pm = power_gl_mixture(mid, d, alpha_two, side, z_a, c_cache, r_cache)
                if pm >= target:
                    hi, p_hi = mid, pm
                else:
                    lo = mid
            n_star, p_star = hi, p_hi

        out.append(f"{n_z} {p_nz:.6f} {n_star} {p_star:.6f}\n")

    sys.stdout.write("".join(out))


if __name__ == "__main__":
    solve()
