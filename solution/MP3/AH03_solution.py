import math
import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    F = data[0]
    SCALE = data[1]
    C = data[2:514]
    pcm = [float(v) for v in data[514:]]

    # Parity-split lane buffers so each 8-tap polyphase dot product is a contiguous 8-slice!
    z8 = [0.0] * 8
    lane_e = [z8 + pcm[31 - q :: 64] for q in range(32)]
    lane_o = [z8 + pcm[32 + (31 - q) :: 64] for q in range(32)]
    C_rev = [tuple(float(C[k + (j << 6)]) for j in range(7, -1, -1)) for k in range(64)]

    # Recursive even/odd symmetric DCT-III basis rows for math.sumprod
    cos = math.cos
    pi = math.pi
    row_odd = [
        tuple(cos((2 * i + 1) * (2 * m + 1) * pi / 64.0) for m in range(16))
        for i in range(16)
    ]
    row_eo = [
        tuple(cos((2 * i + 1) * (2 * m + 1) * pi / 32.0) for m in range(8))
        for i in range(8)
    ]
    row_eeo = [
        tuple(cos((2 * i + 1) * (2 * m + 1) * pi / 16.0) for m in range(4))
        for i in range(4)
    ]
    c1 = cos(pi / 8.0)
    c3 = cos(3.0 * pi / 8.0)
    c2 = cos(pi / 4.0)

    sumprod = math.sumprod
    energy = [0.0] * 32
    Y = [0.0] * 64

    for f in range(F):
        p = f >> 1
        if f & 1 == 0:
            lo_a, hi_a = p + 1, p + 9
            lo_b, hi_b = p, p + 8
            for k in range(32):
                Y[k] = sumprod(C_rev[k], lane_e[k][lo_a:hi_a])
            for q in range(32):
                if q == 16:
                    continue
                Y[32 + q] = sumprod(C_rev[32 + q], lane_o[q][lo_b:hi_b])
        else:
            lo_a, hi_a = p + 1, p + 9
            for k in range(32):
                Y[k] = sumprod(C_rev[k], lane_o[k][lo_a:hi_a])
            for q in range(32):
                if q == 16:
                    continue
                Y[32 + q] = sumprod(C_rev[32 + q], lane_e[q][lo_a:hi_a])

        # Fold Y -> Z (directly separated into Z_even[0..15] and Z_odd[0..15])
        z0 = Y[16]
        z1 = Y[17] + Y[15]
        z2 = Y[18] + Y[14]
        z3 = Y[19] + Y[13]
        z4 = Y[20] + Y[12]
        z5 = Y[21] + Y[11]
        z6 = Y[22] + Y[10]
        z7 = Y[23] + Y[9]
        z8v = Y[24] + Y[8]
        z9 = Y[25] + Y[7]
        z10 = Y[26] + Y[6]
        z11 = Y[27] + Y[5]
        z12 = Y[28] + Y[4]
        z13 = Y[29] + Y[3]
        z14 = Y[30] + Y[2]
        z15 = Y[31] + Y[1]
        z16 = Y[32] + Y[0]
        z17 = Y[33] - Y[63]
        z18 = Y[34] - Y[62]
        z19 = Y[35] - Y[61]
        z20 = Y[36] - Y[60]
        z21 = Y[37] - Y[59]
        z22 = Y[38] - Y[58]
        z23 = Y[39] - Y[57]
        z24 = Y[40] - Y[56]
        z25 = Y[41] - Y[55]
        z26 = Y[42] - Y[54]
        z27 = Y[43] - Y[53]
        z28 = Y[44] - Y[52]
        z29 = Y[45] - Y[51]
        z30 = Y[46] - Y[50]
        z31 = Y[47] - Y[49]

        # 4-pt DCT-III on (z0, z8, z16, z24)
        a0 = z0 + z16 * c2
        a1 = z0 - z16 * c2
        b0 = z8v * c1 + z24 * c3
        b1 = z8v * c3 - z24 * c1
        eee0 = a0 + b0
        eee3 = a0 - b0
        eee1 = a1 + b1
        eee2 = a1 - b1

        # 8-pt even part via 4-element sumprod on (z4, z12, z20, z28)
        z_eeo = (z4, z12, z20, z28)
        eeo0 = sumprod(row_eeo[0], z_eeo)
        eeo1 = sumprod(row_eeo[1], z_eeo)
        eeo2 = sumprod(row_eeo[2], z_eeo)
        eeo3 = sumprod(row_eeo[3], z_eeo)
        ee = (
            eee0 + eeo0, eee1 + eeo1, eee2 + eeo2, eee3 + eeo3,
            eee3 - eeo3, eee2 - eeo2, eee1 - eeo1, eee0 - eeo0,
        )

        # 16-pt even part via 8-element sumprod on (z2, z6, ..., z30)
        z_eo = (z2, z6, z10, z14, z18, z22, z26, z30)
        e_vec = [0.0] * 16
        for i in range(8):
            t = sumprod(row_eo[i], z_eo)
            ei = ee[i]
            e_vec[i] = ei + t
            e_vec[15 - i] = ei - t

        # Full 32-pt via 16-element sumprod on odd Z
        z_odd = (z1, z3, z5, z7, z9, z11, z13, z15, z17, z19, z21, z23, z25, z27, z29, z31)
        for i in range(16):
            o = sumprod(row_odd[i], z_odd)
            ei = e_vec[i]
            s1 = ei + o
            s2 = ei - o
            energy[i] += s1 * s1
            energy[31 - i] += s2 * s2

    inv_scale = 1.0 / SCALE
    E = [round(e * inv_scale) for e in energy]
    peak_band = 0
    peak_val = E[0]
    total_energy = peak_val
    for i in range(1, 32):
        ei = E[i]
        total_energy += ei
        if ei > peak_val:
            peak_val = ei
            peak_band = i

    sys.stdout.write(" ".join(map(str, E)) + "\n")
    sys.stdout.write(f"{peak_band} {total_energy}\n")


if __name__ == "__main__":
    solve()
