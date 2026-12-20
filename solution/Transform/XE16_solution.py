import sys


def solve() -> None:
    toks = sys.stdin.read().split()
    if not toks:
        return
    mode = toks[0]
    w = int(toks[1])
    n = int(toks[2])
    total = w * n
    data = toks[3:3 + total]
    out = [""] * total
    if mode == "SHUFFLE":
        for b in range(w):
            out[b * n:(b + 1) * n] = data[b::w]
    else:
        for b in range(w):
            out[b::w] = data[b * n:(b + 1) * n]
    sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
    solve()
