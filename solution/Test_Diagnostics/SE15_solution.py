import sys
from math import atan, erfc, log1p, pi, sqrt

INV_SQRT2 = 0.7071067811865475244
TWO_OVER_PI = 2.0 / pi


def solve():
    data = sys.stdin.buffer.read().split()
    q = int(data[0])

    # Lazily cached Horner coefficients for df < 25; Hill 395 (zero-loop, <6e-12 err) for df >= 25
    coef_tbl = [None] * 25
    sqrt_tbl = [0.0] * 25
    _erfc = erfc
    _atan = atan
    _sqrt = sqrt
    _log1p = log1p
    _float = float
    _int = int
    _abs = abs

    out = [None] * (q + 1)
    fp_count = 0
    max_gap = -1.0
    idx_max = 0

    idx = 1
    for i in range(q):
        t = _abs(_float(data[idx]))
        df = _int(data[idx + 1]) - 1
        alpha = _float(data[idx + 2])
        idx += 3

        if t == 0.0:
            pz = 1.0
            pt = 1.0
        else:
            pz = _erfc(t * INV_SQRT2)
            t2 = t * t
            if df >= 25:
                a = df - 0.5
                b = 48.0 * a * a
                z2 = a * _log1p(t2 / df)
                z = _sqrt(z2)
                y = (
                    (
                        ((((-0.4 * z2 - 3.3) * z2 - 24.0) * z2 - 85.5) / (0.8 * z2 * z2 + 100.0 + b) + z2 + 3.0)
                        / b
                    )
                    + 1.0
                ) * z
                pt = _erfc(y * INV_SQRT2)
            elif df == 1:
                pt = TWO_OVER_PI * _atan(1.0 / t)
            elif df == 2:
                r = _sqrt(2.0 + t2)
                pt = 2.0 / (r * (r + t))
            elif df == 3:
                denom = 3.0 + t2
                pt = TWO_OVER_PI * (_atan(1.7320508075688772 / t) - t * 1.7320508075688772 / denom)
                if pt < 0.0:
                    pt = 0.0
            elif df == 4:
                denom = 4.0 + t2
                pt = 1.0 - (t / _sqrt(denom)) * (1.0 + 2.0 / denom)
                if pt < 0.0:
                    pt = 0.0
            else:
                coefs = coef_tbl[df]
                if coefs is None:
                    if df & 1:
                        coefs = tuple((k - 1) / k for k in range(df - 2, 1, -2))
                        sqrt_tbl[df] = _sqrt(df)
                    else:
                        coefs = tuple((k - 1) / k for k in range(df - 2, 0, -2))
                    coef_tbl[df] = coefs
                denom = df + t2
                x = df / denom
                s = 1.0
                for c in coefs:
                    s = 1.0 + s * c * x
                if df & 1:
                    sdf = sqrt_tbl[df]
                    pt = TWO_OVER_PI * (_atan(sdf / t) - (t * sdf / denom) * s)
                else:
                    pt = 1.0 - (t / _sqrt(denom)) * s
                if pt < 0.0:
                    pt = 0.0

        if pt < alpha:
            status = "BOTH_REJECT"
        elif pz < alpha:
            status = "FALSE_POS"
            fp_count += 1
        else:
            status = "BOTH_KEEP"

        gap = pt - pz
        if gap < 0.0:
            gap = -gap
        if gap > max_gap:
            max_gap = gap
            idx_max = i

        out[i] = f"{pz:.6f} {pt:.6f} {status}"

    out[q] = f"{fp_count} {idx_max} {max_gap:.6f}\n"
    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    solve()
