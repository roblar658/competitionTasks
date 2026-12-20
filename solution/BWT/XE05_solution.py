import sys


def solve() -> None:
    s = sys.stdin.read().strip()
    if not s:
        return
    n = len(s)
    d = s + s
    rots = [(d[k:k + n], k) for k in range(n)]
    rots.sort()
    last = "".join(r[-1] for r, _ in rots)
    idx = 0
    for pos, (_, k) in enumerate(rots):
        if k == 0:
            idx = pos
            break
    sys.stdout.write(f"{last}\n{idx}\n")


if __name__ == "__main__":
    solve()
