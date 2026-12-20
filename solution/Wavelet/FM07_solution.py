import math
import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    a = list(map(float, data[2 : 2 + n]))

    s3 = math.sqrt(3.0)
    denom = 4.0 * math.sqrt(2.0)
    h0 = (1.0 + s3) / denom
    h1 = (3.0 + s3) / denom
    h2 = (3.0 - s3) / denom
    h3 = (1.0 - s3) / denom
    g0, g1, g2, g3 = h3, -h2, h1, -h0
    sumprod = math.sumprod

    detail_energies = []
    for _ in range(levels):
        x0 = a[0::2]
        x1 = a[1::2]
        x2 = x0[1:] + [x0[0]]
        x3 = x1[1:] + [x1[0]]
        d = [g0 * v0 + g1 * v1 + g2 * v2 + g3 * v3 for v0, v1, v2, v3 in zip(x0, x1, x2, x3)]
        detail_energies.append(round(sumprod(d, d)))
        a = [h0 * v0 + h1 * v1 + h2 * v2 + h3 * v3 for v0, v1, v2, v3 in zip(x0, x1, x2, x3)]

    res = [round(sumprod(a, a))]
    res.extend(reversed(detail_energies))
    sys.stdout.write(" ".join(map(str, res)) + "\n")


if __name__ == "__main__":
    main()
