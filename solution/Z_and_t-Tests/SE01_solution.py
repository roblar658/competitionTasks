import sys
from itertools import compress, repeat
from math import sqrt, sumprod
from operator import gt, sub


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    mode = lines[0].strip()
    hdr = lines[1].split()
    n = int(hdr[0])
    xs = list(map(float, lines[2].split()))
    if mode == b"KNOWN":
        center = float(hdr[1])
        scale = float(hdr[2])
        abs_d = list(map(abs, map(sub, xs, repeat(center))))
    else:
        center = sum(xs) / n
        abs_d = list(map(abs, map(sub, xs, repeat(center))))
        scale = sqrt(sumprod(abs_d, abs_d) / (n - 1))

    idx_max = abs_d.index(max(abs_d))
    z_max = (xs[idx_max] - center) / scale

    r1 = list(compress(abs_d, map(gt, abs_d, repeat(scale))))
    c1 = n - len(r1)
    r2 = list(compress(r1, map(gt, r1, repeat(2.0 * scale))))
    c2 = len(r1) - len(r2)
    cout = sum(map(gt, r2, repeat(3.0 * scale)))
    c3 = len(r2) - cout

    inv_n = 100.0 / n
    c12 = c1 + c2
    center += 0.0
    z_max += 0.0
    sys.stdout.write(
        f"{center:.4f} {scale:.4f}\n"
        f"{c1} {c2} {c3} {cout}\n"
        f"{idx_max} {z_max:.4f}\n"
        f"{c1 * inv_n:.4f} {c12 * inv_n:.4f} {(c12 + c3) * inv_n:.4f}\n"
    )


if __name__ == "__main__":
    solve()
