import sys


def solve() -> None:
    s = sys.stdin.buffer.read().strip()
    if not s:
        return
    n = len(s)
    perm = sorted(range(n), key=s.__getitem__)
    lf = [0] * n
    for f_idx, l_idx in enumerate(perm):
        lf[l_idx] = f_idx
    f_bytes = bytes(map(s.__getitem__, perm))
    sys.stdout.buffer.write(f_bytes + b"\n" + " ".join(map(str, lf)).encode() + b"\n")


if __name__ == "__main__":
    solve()
