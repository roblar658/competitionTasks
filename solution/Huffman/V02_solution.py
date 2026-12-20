from operator import add
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    l_max = int(data[1])
    w = sorted(map(int, data[2 : 2 + n]))

    prev = w[:]
    for _ in range(l_max - 1):
        pkgs = list(map(add, prev[0::2], prev[1::2]))
        prev = sorted(w + pkgs)

    sys.stdout.write(f"{sum(prev[: 2 * n - 2])}\n")


if __name__ == "__main__":
    solve()
