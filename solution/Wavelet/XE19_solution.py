from bisect import bisect_left
from itertools import repeat
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().replace(b"-", b"").split()
    if not raw:
        return
    n = int(raw[0])
    q = int(raw[1])
    abs_d = list(map(int, raw[2:2 + n]))
    abs_d.sort()
    qs = map(int, raw[2 + n:2 + n + q])
    res = map(str, map(n.__sub__, map(bisect_left, repeat(abs_d), qs)))
    sys.stdout.write(" ".join(res) + "\n")


if __name__ == "__main__":
    solve()
