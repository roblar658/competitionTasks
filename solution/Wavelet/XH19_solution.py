from math import sumprod
import sys

H0 = 0.3326705529500826
H1 = 0.8068915093110925
H2 = 0.4598775021184915
H3 = -0.1350110200102546
H4 = -0.0854412738820267
H5 = 0.0352262918857096
G0, G1, G2, G3, G4, G5 = H5, -H4, H3, -H2, H1, -H0


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    n = data[0]
    levels = data[1]

    # Build N x N float matrix and compute exact initial energy
    mat = []
    pos = 2
    e_cur = 0.0
    for _ in range(n):
        row = list(map(float, data[pos : pos + n]))
        pos += n
        e_cur += sumprod(row, row)
        mat.append(row)

    h0, h1, h2, h3, h4, h5 = H0, H1, H2, H3, H4, H5
    g0, g1, g2, g3, g4, g5 = G0, G1, G2, G3, G4, G5

    # Store (LH_l, HL_l, HH_l) per level l = 1..L, then output [LL_L, LH_L, HL_L, HH_L, ..., LH_1, HL_1, HH_1]
    level_triples = []
    m = n
    for _ in range(levels):
        half = m >> 1
        a_rows = []
        d_rows = []
        a_app = a_rows.append
        d_app = d_rows.append
        e_a = 0.0

        # Step 1: 1D periodic db3 on each row -> split into A_row (m x half) and D_row (m x half)
        if m >= 4:
            for row in mat:
                ext = row + row[:4]
                ra = [
                    h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 + h4 * v4 + h5 * v5
                    for v0, v1, v2, v3, v4, v5 in zip(
                        ext[0:m:2],
                        ext[1:m:2],
                        ext[2 : m + 2 : 2],
                        ext[3 : m + 2 : 2],
                        ext[4 : m + 4 : 2],
                        ext[5 : m + 4 : 2],
                    )
                ]
                rd = [
                    g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3 + g4 * v4 + g5 * v5
                    for v0, v1, v2, v3, v4, v5 in zip(
                        ext[0:m:2],
                        ext[1:m:2],
                        ext[2 : m + 2 : 2],
                        ext[3 : m + 2 : 2],
                        ext[4 : m + 4 : 2],
                        ext[5 : m + 4 : 2],
                    )
                ]
                e_a += sumprod(ra, ra)
                a_app(ra)
                d_app(rd)
        else:
            for row in mat:
                ext = row * 3
                v0, v1, v2, v3, v4, v5 = ext
                ra = [h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 + h4 * v4 + h5 * v5]
                rd = [g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3 + g4 * v4 + g5 * v5]
                e_a += ra[0] * ra[0]
                a_app(ra)
                d_app(rd)

        e_d = e_cur - e_a

        # Step 2: Column LOW-PASS only (no transpose!) via Parseval subtraction -> eliminates HL and HH!
        a_ext = a_rows + a_rows[:4] if m >= 4 else a_rows * 3
        d_ext = d_rows + d_rows[:4] if m >= 4 else d_rows * 3

        ll_mat = []
        ll_app = ll_mat.append
        e_ll = 0.0
        e_lh = 0.0
        for i in range(half):
            i2 = i << 1
            ar0, ar1, ar2, ar3, ar4, ar5 = a_ext[i2 : i2 + 6]
            r_ll = [
                h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 + h4 * v4 + h5 * v5
                for v0, v1, v2, v3, v4, v5 in zip(ar0, ar1, ar2, ar3, ar4, ar5)
            ]
            e_ll += sumprod(r_ll, r_ll)
            ll_app(r_ll)

            dr0, dr1, dr2, dr3, dr4, dr5 = d_ext[i2 : i2 + 6]
            r_lh = [
                h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 + h4 * v4 + h5 * v5
                for v0, v1, v2, v3, v4, v5 in zip(dr0, dr1, dr2, dr3, dr4, dr5)
            ]
            e_lh += sumprod(r_lh, r_lh)

        e_hl = e_a - e_ll
        e_hh = e_d - e_lh
        level_triples.append((e_lh, e_hl, e_hh))

        mat = ll_mat
        e_cur = e_ll
        m = half

    out = [round(e_cur)]
    for e_lh, e_hl, e_hh in reversed(level_triples):
        out.append(round(e_lh))
        out.append(round(e_hl))
        out.append(round(e_hh))

    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    solve()
