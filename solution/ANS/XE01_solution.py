import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    p = int(raw[0])
    k = int(raw[1])
    x = int(raw[2])
    m = 1 << p

    tbl = [None] * 91
    cum = 0
    idx = 3
    for _ in range(k):
        ch = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        tbl[ch] = (f, m - f, cum)
        cum += f

    for f, mf, c in map(tbl.__getitem__, raw[idx]):
        x += (x // f) * mf + c

    sys.stdout.write(f"{x}\n")


if __name__ == "__main__":
    solve()
