import sys
from math import ceil, erfc, exp, log, sqrt

INV_SQRT2 = 0.7071067811865475
SQRT_2PI = 2.5066282746310002


def norm_ppf_bsm(p: float) -> float:
    y = p - 0.5
    if -0.42 < y < 0.42:
        r = y * y
        x = (
            y
            * (((-25.44106049637 * r + 41.39119773534) * r - 18.61500062529) * r + 2.50662823884)
            / ((((3.13082909833 * r - 21.06224101826) * r + 23.08336743743) * r - 8.47351093090) * r + 1.0)
        )
    else:
        r = p if y < 0.0 else 1.0 - p
        k = log(-log(r))
        x = (
            (((((((0.0000003960315187 * k + 0.0000002888167364) * k + 0.0000321767881768) * k + 0.0003951896511919) * k + 0.0038405729373609) * k + 0.0276438810333863) * k + 0.1607979714918209) * k + 0.9761690190917186) * k
            + 0.3374754822726147
        )
        if y < 0.0:
            x = -x
    e = 0.5 * erfc(-x * INV_SQRT2) - p
    u = e * SQRT_2PI * exp(0.5 * x * x)
    return x - u / (1.0 + 0.5 * x * u)


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    q = int(lines[0])
    _float = float
    _int = int
    _ceil = ceil
    _erfc = erfc
    _sqrt = sqrt
    inv_s2 = INV_SQRT2
    ppf = norm_ppf_bsm

    zc_cache: dict[bytes, float] = {}
    zb_cache: dict[bytes, tuple[float, float]] = {}

    out: list[str] = []
    append = out.append

    for line in lines[1 : q + 1]:
        d_b, s1_b, s2_b, a_b, pt_b, r_b, np_b = line.split()
        delta = _float(d_b)
        s1 = _float(s1_b)
        s2 = _float(s2_b)
        r = _float(r_b)
        n1_pil = _int(np_b)

        zc = zc_cache.get(a_b)
        if zc is None:
            zc = ppf(1.0 - 0.5 * _float(a_b))
            zc_cache[a_b] = zc

        zb_pair = zb_cache.get(pt_b)
        if zb_pair is None:
            pt = _float(pt_b)
            zb = ppf(pt)
            zb_cache[pt_b] = (pt, zb)
        else:
            pt, zb = zb_pair

        s1_sq = s1 * s1
        s2_sq = s2 * s2

        n2_pil = _ceil(r * n1_pil)
        lam_pil = delta / _sqrt(s1_sq / n1_pil + s2_sq / n2_pil)
        pil_pow = 0.5 * (_erfc((zc - lam_pil) * inv_s2) + _erfc((zc + lam_pil) * inv_s2))

        zsum = zc + zb
        n1 = _ceil((zsum * zsum * (s1_sq + s2_sq / r)) / (delta * delta))
        if n1 < 1:
            n1 = 1

        n2 = _ceil(r * n1)
        lam = delta / _sqrt(s1_sq / n1 + s2_sq / n2)
        if zc + lam < 8.5:
            ach = 0.5 * (_erfc((zc - lam) * inv_s2) + _erfc((zc + lam) * inv_s2))
        else:
            ach = 0.5 * _erfc((zc - lam) * inv_s2)

        if ach < pt:
            while ach < pt:
                n1 += 1
                n2 = _ceil(r * n1)
                lam = delta / _sqrt(s1_sq / n1 + s2_sq / n2)
                if zc + lam < 8.5:
                    ach = 0.5 * (_erfc((zc - lam) * inv_s2) + _erfc((zc + lam) * inv_s2))
                else:
                    ach = 0.5 * _erfc((zc - lam) * inv_s2)
        else:
            while n1 > 1:
                p1 = n1 - 1
                p2 = _ceil(r * p1)
                lam = delta / _sqrt(s1_sq / p1 + s2_sq / p2)
                if zc + lam < 8.5:
                    pp = 0.5 * (_erfc((zc - lam) * inv_s2) + _erfc((zc + lam) * inv_s2))
                else:
                    pp = 0.5 * _erfc((zc - lam) * inv_s2)
                if pp >= pt:
                    n1 = p1
                    n2 = p2
                    ach = pp
                else:
                    break

        append("%.6f %.6f %.6f %d %d %.6f" % (zc, zb, pil_pow, n1, n2, ach))

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
