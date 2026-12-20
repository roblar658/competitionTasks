import sys


def solve() -> None:
    toks = sys.stdin.read().split()
    if not toks:
        return
    mode = toks[0]
    vals = map(int, toks[2:])
    out = []
    append = out.append
    if mode == "ENC":
        for x in vals:
            append(str(x ^ (x >> 1)))
    else:
        for g in vals:
            g ^= g >> 1
            g ^= g >> 2
            g ^= g >> 4
            g ^= g >> 8
            g ^= g >> 16
            g ^= g >> 32
            append(str(g))
    sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
    solve()
