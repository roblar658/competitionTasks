import sys

ALPHA = -103949
BETA = -3472
GAMMA = 57862
DELTA = 29066


def fp(v: int) -> int:
    return (v + 32768) // 65536


def forward_transform(a: list[int], n: int, levels: int) -> None:
    for level in range(1, levels + 1):
        m = n >> (level - 1)
        half = m >> 1

        s = a[0:m:2]
        d = a[1:m:2]

        for i in range(half):
            d[i] += fp(ALPHA * (s[i] + s[min(i + 1, half - 1)]))

        for i in range(half):
            s[i] += fp(BETA * (d[max(i - 1, 0)] + d[i]))

        for i in range(half):
            d[i] += fp(GAMMA * (s[i] + s[min(i + 1, half - 1)]))

        for i in range(half):
            s[i] += fp(DELTA * (d[max(i - 1, 0)] + d[i]))

        a[0:half] = s
        a[half:m] = d


def inverse_transform(a: list[int], n: int, levels: int) -> None:
    for level in range(levels, 0, -1):
        m = n >> (level - 1)
        half = m >> 1

        s = a[0:half]
        d = a[half:m]

        for i in range(half):
            s[i] -= fp(DELTA * (d[max(i - 1, 0)] + d[i]))

        for i in range(half):
            d[i] -= fp(GAMMA * (s[i] + s[min(i + 1, half - 1)]))

        for i in range(half):
            s[i] -= fp(BETA * (d[max(i - 1, 0)] + d[i]))

        for i in range(half):
            d[i] -= fp(ALPHA * (s[i] + s[min(i + 1, half - 1)]))

        a[0:m:2] = s
        a[1:m:2] = d


def main() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    mode = data[0]
    n = int(data[1])
    levels = int(data[2])
    a = [int(x) for x in data[3 : 3 + n]]

    if mode == "FWD":
        forward_transform(a, n, levels)
    elif mode == "INV":
        inverse_transform(a, n, levels)

    print(" ".join(map(str, a)))


if __name__ == "__main__":
    main()
