import sys
from math import sumprod

def solve():
    data = sys.stdin.read().split()
    x = list(map(int, data[1:]))

    r0 = sumprod(x, x)
    r1 = sumprod(x[:-1], x[1:])
    r2 = sumprod(x[:-2], x[2:])

    det = r0 * r0 - r1 * r1
    q1 = round(1024.0 * (r1 * (r0 - r2)) / det)
    q2 = round(1024.0 * (r0 * r2 - r1 * r1) / det)

    _abs = abs
    l1 = sum(
        _abs(x0 - ((q1 * x1 + q2 * x2 + 512) >> 10))
        for x0, x1, x2 in zip(x[2:], x[1:-1], x[:-2])
    )
    sys.stdout.write(f"{q1} {q2} {l1}\n")

if __name__ == "__main__":
    solve()
