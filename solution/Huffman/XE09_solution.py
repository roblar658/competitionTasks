import sys


def solve() -> None:
    toks = sys.stdin.read().split()
    if not toks:
        return
    k = int(toks[0])
    tbl = {}
    idx = 1
    for _ in range(k):
        tbl[toks[idx]] = toks[idx + 1]
        idx += 2
    s = toks[idx]
    bits = "".join(map(tbl.__getitem__, s))
    total = len(bits)
    saved = (len(s) << 3) - total
    sys.stdout.write(f"{total} {saved}\n{bits}\n")


if __name__ == "__main__":
    solve()
