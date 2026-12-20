import sys


def solve() -> None:
    toks = sys.stdin.read().split()
    if not toks:
        return
    k = int(toks[0])
    tbl = {}
    total = 0
    idx = 1
    for _ in range(k):
        ch = toks[idx]
        f = int(toks[idx + 1])
        idx += 2
        tbl[ch] = (total, total + f)
        total += f

    low = 0
    high = 1
    denom = 1
    for ch in toks[idx]:
        c_lo, c_hi = tbl[ch]
        w = high - low
        base = low * total
        low = base + w * c_lo
        high = base + w * c_hi
        denom *= total

    sys.stdout.write(f"{low} {high} {denom}\n")


if __name__ == "__main__":
    solve()
