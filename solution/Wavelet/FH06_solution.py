import math
import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    vals = list(map(float, data[2 : 2 + n * n]))
    rows = [vals[i * n : (i + 1) * n] for i in range(n)]

    s3 = math.sqrt(3.0)
    denom = 4.0 * math.sqrt(2.0)
    h0 = (1.0 + s3) / denom
    h1 = (3.0 + s3) / denom
    h2 = (3.0 - s3) / denom
    h3 = (1.0 - s3) / denom
    g0, g1, g2, g3 = h3, -h2, h1, -h0

    rev_energies = []
    m = n
    cur = rows
    for _ in range(levels):
        half = m >> 1
        r_left = []
        r_right = []
        e_left = 0.0
        e_right = 0.0
        for r in range(m):
            row = cur[r]
            a = [0.0] * half
            d = [0.0] * half
            # Interior i = 0..half-2 (no modulo)
            for i in range(half - 1):
                j = i << 1
                v0 = row[j]
                v1 = row[j + 1]
                v2 = row[j + 2]
                v3 = row[j + 3]
                av = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3
                dv = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3
                a[i] = av
                d[i] = dv
                e_left += av * av
                e_right += dv * dv
            # Last wrap element i = half - 1
            j = m - 2
            v0 = row[j]
            v1 = row[j + 1]
            v2 = row[0]
            v3 = row[1]
            av = h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3
            dv = g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3
            a[half - 1] = av
            d[half - 1] = dv
            e_left += av * av
            e_right += dv * dv
            r_left.append(a)
            r_right.append(d)

        ll = []
        e_ll = 0.0
        e_lh = 0.0
        for i in range(half):
            i0 = i << 1
            i1 = i0 + 1
            i2 = (i0 + 2) % m
            i3 = (i0 + 3) % m
            l0, l1, l2, l3 = r_left[i0], r_left[i1], r_left[i2], r_left[i3]
            ll_row = [h0 * a + h1 * b + h2 * c + h3 * d for a, b, c, d in zip(l0, l1, l2, l3)]
            for v in ll_row:
                e_ll += v * v
            ll.append(ll_row)

            r0, r1, r2, r3 = r_right[i0], r_right[i1], r_right[i2], r_right[i3]
            for a, b, c, d in zip(r0, r1, r2, r3):
                v = h0 * a + h1 * b + h2 * c + h3 * d
                e_lh += v * v

        rev_energies.append(e_right - e_lh)
        rev_energies.append(e_left - e_ll)
        rev_energies.append(e_lh)
        cur = ll
        m = half

    rev_energies.append(e_ll)
    rev_energies.reverse()
    sys.stdout.write(" ".join(str(round(e)) for e in rev_energies) + "\n")


if __name__ == "__main__":
    main()
