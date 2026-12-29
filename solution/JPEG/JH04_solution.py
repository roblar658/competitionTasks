import math
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    BR = int(raw[0])
    BC = int(raw[1])
    W = 2 * BC
    vals = list(map(float, raw[2:]))

    pi = math.pi
    inv_sqrt8 = 1.0 / math.sqrt(8.0)
    inv_sqrt2 = 1.0 / math.sqrt(2.0)

    C8 = [
        [
            (inv_sqrt8 if u == 0 else 0.5) * math.cos((2 * x + 1) * u * pi / 16.0)
            for x in range(8)
        ]
        for u in range(8)
    ]
    C4 = [
        [
            (0.5 if m == 0 else inv_sqrt2) * math.cos((2 * r + 1) * m * pi / 8.0)
            for r in range(4)
        ]
        for m in range(4)
    ]
    # A_L[u][m] for odd u = 1, 3, 5, 7 (for even u = 2m, A_L[2m][m] = inv_sqrt2, others 0!)
    # A_R[u][m] = (-1)^(u + m) * A_L[u][m]
    AL = [[sum(C8[u][r] * C4[m][r] for r in range(4)) for m in range(4)] for u in range(8)]

    a10, a11, a12, a13 = AL[1]
    a30, a31, a32, a33 = AL[3]
    a50, a51, a52, a53 = AL[5]
    a70, a71, a72, a73 = AL[7]

    c1 = math.cos(pi / 16.0)
    s1 = math.sin(pi / 16.0)
    c2 = math.cos(2.0 * pi / 16.0)
    s2 = math.sin(2.0 * pi / 16.0)
    c3 = math.cos(3.0 * pi / 16.0)
    s3 = math.sin(3.0 * pi / 16.0)

    # Strategy 3: Direct Full-Macroblock Even/Odd Butterfly Natarajan-Vasudev
    # Exploits A_L even-row diagonality + A_R sign symmetry:
    #   For each macroblock, computes H_ab (4x4), then merges via even/odd butterflies
    #   to produce the exact 8x8 D_out(mr, mc) matrix directly in DCT domain!
    n_blocks = 4 * BR * BC
    Hs = [None] * n_blocks

    for b in range(n_blocks):
        o = b << 6
        # Compute H = 0.5 * B2 * D * B2^T as flat 16-tuple
        h00 = 0.5 * vals[o]
        h01 = 0.5 * (c1 * vals[o + 1] - s1 * vals[o + 7])
        h02 = 0.5 * (c2 * vals[o + 2] - s2 * vals[o + 6])
        h03 = 0.5 * (c3 * vals[o + 3] - s3 * vals[o + 5])

        t10 = c1 * vals[o + 8] - s1 * vals[o + 56]
        t11 = c1 * vals[o + 9] - s1 * vals[o + 57]
        t12 = c1 * vals[o + 10] - s1 * vals[o + 58]
        t13 = c1 * vals[o + 11] - s1 * vals[o + 59]
        t15 = c1 * vals[o + 13] - s1 * vals[o + 61]
        t16 = c1 * vals[o + 14] - s1 * vals[o + 62]
        t17 = c1 * vals[o + 15] - s1 * vals[o + 63]
        h10 = 0.5 * t10
        h11 = 0.5 * (c1 * t11 - s1 * t17)
        h12 = 0.5 * (c2 * t12 - s2 * t16)
        h13 = 0.5 * (c3 * t13 - s3 * t15)

        t20 = c2 * vals[o + 16] - s2 * vals[o + 48]
        t21 = c2 * vals[o + 17] - s2 * vals[o + 49]
        t22 = c2 * vals[o + 18] - s2 * vals[o + 50]
        t23 = c2 * vals[o + 19] - s2 * vals[o + 51]
        t25 = c2 * vals[o + 21] - s2 * vals[o + 53]
        t26 = c2 * vals[o + 22] - s2 * vals[o + 54]
        t27 = c2 * vals[o + 23] - s2 * vals[o + 55]
        h20 = 0.5 * t20
        h21 = 0.5 * (c1 * t21 - s1 * t27)
        h22 = 0.5 * (c2 * t22 - s2 * t26)
        h23 = 0.5 * (c3 * t23 - s3 * t25)

        t30 = c3 * vals[o + 24] - s3 * vals[o + 40]
        t31 = c3 * vals[o + 25] - s3 * vals[o + 41]
        t32 = c3 * vals[o + 26] - s3 * vals[o + 42]
        t33 = c3 * vals[o + 27] - s3 * vals[o + 43]
        t35 = c3 * vals[o + 29] - s3 * vals[o + 45]
        t36 = c3 * vals[o + 30] - s3 * vals[o + 46]
        t37 = c3 * vals[o + 31] - s3 * vals[o + 47]
        h30 = 0.5 * t30
        h31 = 0.5 * (c1 * t31 - s1 * t37)
        h32 = 0.5 * (c2 * t32 - s2 * t36)
        h33 = 0.5 * (c3 * t33 - s3 * t35)

        Hs[b] = (
            h00, h01, h02, h03,
            h10, h11, h12, h13,
            h20, h21, h22, h23,
            h30, h31, h32, h33,
        )

    dc_energy = 0.0
    ac_energy = 0.0
    d_out00 = None

    for mr in range(BR):
        r0 = (mr << 1) * W
        r1 = r0 + W
        for mc in range(BC):
            c0 = mc << 1
            H00 = Hs[r0 + c0]
            H01 = Hs[r0 + c0 + 1]
            H10 = Hs[r1 + c0]
            H11 = Hs[r1 + c0 + 1]

            # Horizontal butterfly: T_top = H00 * AL^T + H01 * AR^T (4x8)
            # Since AR[v][n] = (-1)^(v+n) * AL[v][n]:
            #   even v (0,2,4,6): only n = v//2 is nonzero -> AL[2n][n] = inv_sqrt2, AR[2n][n] = (-1)^n * inv_sqrt2
            #   odd v (1,3,5,7): n=0,2 have v+n odd (use H00 - H01); n=1,3 have v+n even (use H00 + H01)
            T_top = [None] * 4
            T_bot = [None] * 4
            for m in range(4):
                off4 = m << 2
                # Top
                p0 = H00[off4] + H01[off4]
                d0 = H00[off4] - H01[off4]
                p1 = H00[off4 + 1] + H01[off4 + 1]
                d1 = H00[off4 + 1] - H01[off4 + 1]
                p2 = H00[off4 + 2] + H01[off4 + 2]
                d2 = H00[off4 + 2] - H01[off4 + 2]
                p3 = H00[off4 + 3] + H01[off4 + 3]
                d3 = H00[off4 + 3] - H01[off4 + 3]
                T_top[m] = (
                    inv_sqrt2 * p0,
                    a10 * d0 + a11 * p1 + a12 * d2 + a13 * p3,
                    inv_sqrt2 * d1,
                    a30 * d0 + a31 * p1 + a32 * d2 + a33 * p3,
                    inv_sqrt2 * p2,
                    a50 * d0 + a51 * p1 + a52 * d2 + a53 * p3,
                    inv_sqrt2 * d3,
                    a70 * d0 + a71 * p1 + a72 * d2 + a73 * p3,
                )
                # Bottom
                p0 = H10[off4] + H11[off4]
                d0 = H10[off4] - H11[off4]
                p1 = H10[off4 + 1] + H11[off4 + 1]
                d1 = H10[off4 + 1] - H11[off4 + 1]
                p2 = H10[off4 + 2] + H11[off4 + 2]
                d2 = H10[off4 + 2] - H11[off4 + 2]
                p3 = H10[off4 + 3] + H11[off4 + 3]
                d3 = H10[off4 + 3] - H11[off4 + 3]
                T_bot[m] = (
                    inv_sqrt2 * p0,
                    a10 * d0 + a11 * p1 + a12 * d2 + a13 * p3,
                    inv_sqrt2 * d1,
                    a30 * d0 + a31 * p1 + a32 * d2 + a33 * p3,
                    inv_sqrt2 * p2,
                    a50 * d0 + a51 * p1 + a52 * d2 + a53 * p3,
                    inv_sqrt2 * d3,
                    a70 * d0 + a71 * p1 + a72 * d2 + a73 * p3,
                )

            # Vertical butterfly: D_out = AL * T_top + AR * T_bot (8x8)
            tt0, tt1, tt2, tt3 = T_top
            tb0, tb1, tb2, tb3 = T_bot
            if mr == 0 and mc == 0:
                d_out00 = [[0.0] * 8 for _ in range(8)]
            for v in range(8):
                p0 = tt0[v] + tb0[v]
                d0 = tt0[v] - tb0[v]
                p1 = tt1[v] + tb1[v]
                d1 = tt1[v] - tb1[v]
                p2 = tt2[v] + tb2[v]
                d2 = tt2[v] - tb2[v]
                p3 = tt3[v] + tb3[v]
                d3 = tt3[v] - tb3[v]

                y0 = inv_sqrt2 * p0
                y1 = a10 * d0 + a11 * p1 + a12 * d2 + a13 * p3
                y2 = inv_sqrt2 * d1
                y3 = a30 * d0 + a31 * p1 + a32 * d2 + a33 * p3
                y4 = inv_sqrt2 * p2
                y5 = a50 * d0 + a51 * p1 + a52 * d2 + a53 * p3
                y6 = inv_sqrt2 * d3
                y7 = a70 * d0 + a71 * p1 + a72 * d2 + a73 * p3

                if v == 0:
                    dc_energy += y0 * y0
                    ac_energy += y1 * y1 + y2 * y2 + y3 * y3 + y4 * y4 + y5 * y5 + y6 * y6 + y7 * y7
                else:
                    ac_energy += y0 * y0 + y1 * y1 + y2 * y2 + y3 * y3 + y4 * y4 + y5 * y5 + y6 * y6 + y7 * y7

                if mr == 0 and mc == 0:
                    d_out00[0][v] = y0
                    d_out00[1][v] = y1
                    d_out00[2][v] = y2
                    d_out00[3][v] = y3
                    d_out00[4][v] = y4
                    d_out00[5][v] = y5
                    d_out00[6][v] = y6
                    d_out00[7][v] = y7

    out_lines = [f"{round(dc_energy)} {round(ac_energy)}"]
    for u in range(8):
        out_lines.append(" ".join(str(round(x)) for x in d_out00[u]))
    sys.stdout.write("\n".join(out_lines) + "\n")


if __name__ == "__main__":
    solve()
