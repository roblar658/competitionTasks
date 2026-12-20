from math import gcd
from operator import mul
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    n = int(raw[0])
    ps = list(map(int, raw[1:1 + n]))
    den = sum(ps)
    num = sum(map(mul, range(n), ps))
    g = gcd(num, den)
    sys.stdout.write(f"{num // g}/{den // g}\n")


if __name__ == "__main__":
    solve()
