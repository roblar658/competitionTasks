import sys


def solve() -> None:
    it = map(int, sys.stdin.buffer.read().split())
    try:
        n = next(it)
    except StopIteration:
        return

    b1 = next(it) - 1
    p = next(it)

    dp_f = b1
    dp_u = next(it)

    for v in it:
        nf = dp_u + p
        nu = dp_f + p
        dp_f = b1 + (dp_f if dp_f < nf else nf)
        dp_u = v + (dp_u if dp_u < nu else nu)

    sys.stdout.write(f"{(dp_f if dp_f < dp_u else dp_u) + n}\n")


if __name__ == "__main__":
    solve()
