import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    n = int(raw[0])
    b = int(raw[1])
    p = int(raw[2])
    it = map(int, raw[3:3 + n])

    if p == 0:
        b1 = b - 1
        ans = sum(b if v >= b1 else v + 1 for v in it)
        sys.stdout.write(f"{ans}\n")
        return

    delta = 1 - b
    neg_p = -p
    f = 0
    d = next(it) + delta
    for v in it:
        w = v + delta
        if d < neg_p:
            f += d + p
            d = neg_p + w
        elif d > p:
            d = p + w
        else:
            d += w

    ans = n * b + f + (d if d < 0 else 0)
    sys.stdout.write(f"{ans}\n")


if __name__ == "__main__":
    solve()
