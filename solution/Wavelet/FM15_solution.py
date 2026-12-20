import math
import sys
from itertools import chain, repeat
from operator import add, rshift, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    k = int(data[1])
    x = list(map(int, data[2 : 2 + n]))

    if k == 0:
        sse = math.sumprod(x, x)
        sys.stdout.write(f"{sse}\n" + " ".join(["0"] * n) + "\n")
        return
    if k == n:
        sys.stdout.write("0\n" + " ".join(map(str, x)) + "\n")
        return

    rep1 = repeat(1)
    levels = n.bit_length() - 1
    cur = x
    details = []
    for _ in range(levels):
        ev = cur[0::2]
        od = cur[1::2]
        details.append(list(map(sub, ev, od)))
        cur = list(map(rshift, map(add, ev, od), rep1))

    details.reverse()
    c = list(chain(cur, *details))

    # Top-K by |c[i]|, smallest index i first on ties (Python sort is stable even with reverse=True)
    abs_c = list(map(abs, c))
    top_idx = sorted(range(n), key=abs_c.__getitem__, reverse=True)[:k]
    kept = [0] * n
    for idx in top_idx:
        kept[idx] = c[idx]

    # Inverse Haar S-transform
    s = kept[:1]
    pos = 1
    for _ in range(levels):
        d = kept[pos : pos << 1]
        od = list(map(sub, s, map(rshift, d, rep1)))
        out = [0] * (pos << 1)
        out[1::2] = od
        out[0::2] = map(add, od, d)
        s = out
        pos <<= 1

    diff = list(map(sub, x, s))
    sse = math.sumprod(diff, diff)
    sys.stdout.write(f"{sse}\n" + " ".join(map(str, s)) + "\n")


if __name__ == "__main__":
    main()
