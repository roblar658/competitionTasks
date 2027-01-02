import sys
from math import erfc, sqrt


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    q = int(lines[0])
    inv_sqrt2 = 0.7071067811865475
    _float = float
    _erfc = erfc
    _sqrt = sqrt
    sq_cache: dict[bytes, float] = {}
    out: list[str] = []
    append = out.append
    rej = 0

    for line in lines[1 : q + 1]:
        xb_b, m0_b, sg_b, n_b, a_b, tl = line.split()
        sq = sq_cache.get(n_b)
        if sq is None:
            sq = _sqrt(_float(n_b))
            sq_cache[n_b] = sq
        z = (_float(xb_b) - _float(m0_b)) * sq / _float(sg_b)
        a = _float(a_b)
        az = -z if z < 0.0 else z
        p2 = _erfc(az * inv_sqrt2)
        t = 0.5 * p2
        phi = 1.0 - t if z >= 0.0 else t
        c = tl[0]
        if c == 84:
            p = p2
        elif c == 76:
            p = phi
        else:
            p = t if z >= 0.0 else 1.0 - t
        z += 0.0
        if p < a:
            rej += 1
            append("%.6f %.6f %.6f REJECT" % (z, phi, p))
        else:
            append("%.6f %.6f %.6f KEEP" % (z, phi, p))

    append("%d %d\n" % (rej, q - rej))
    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    solve()
