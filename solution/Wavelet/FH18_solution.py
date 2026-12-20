import sys
from math import sumprod

H0 = 0.3326705529500826
H1 = 0.8068915093110925
H2 = 0.4598775021184915
H3 = -0.1350110200102546
H4 = -0.0854412738820267
H5 = 0.0352262918857096
G0, G1, G2, G3, G4, G5 = H5, -H4, H3, -H2, H1, -H0


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    thresh = float(data[2])
    a = list(map(float, data[3 : 3 + n]))

    e_tot = sumprod(a, a)
    if e_tot == 0.0:
        print("0 0")
        return

    h0, h1, h2, h3, h4, h5 = H0, H1, H2, H3, H4, H5
    g0, g1, g2, g3, g4, g5 = G0, G1, G2, G3, G4, G5
    neg_t = -thresh
    kept = 0
    e_kept = 0.0
    m = n

    for _ in range(levels):
        ext = a + a[:4] if m >= 4 else a * 3
        nxt = []
        nxt_app = nxt.append
        for v0, v1, v2, v3, v4, v5 in zip(
            ext[0:m:2],
            ext[1:m:2],
            ext[2 : m + 2 : 2],
            ext[3 : m + 2 : 2],
            ext[4 : m + 4 : 2],
            ext[5 : m + 4 : 2],
        ):
            nxt_app(h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 + h4 * v4 + h5 * v5)
            dv = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3 + g4 * v4 + g5 * v5
            if dv >= thresh or dv <= neg_t:
                kept += 1
                e_kept += dv * dv
        a = nxt
        m >>= 1

    for v in a:
        if v >= thresh or v <= neg_t:
            kept += 1
            e_kept += v * v

    print(kept, round(10000.0 * e_kept / e_tot))


if __name__ == "__main__":
    main()
