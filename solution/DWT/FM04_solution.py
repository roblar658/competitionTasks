import sys
from itertools import chain, repeat
from operator import add, rshift, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    cur = list(map(int, data[2 : 2 + n]))

    rep1 = repeat(1)
    rep2 = repeat(2)
    details = []

    for _ in range(levels):
        m = len(cur)
        if m < 2:
            break
        s = cur[0::2]
        d = cur[1::2]
        if m & 1:
            d = list(map(sub, d, map(rshift, map(add, s[:-1], s[1:]), rep1)))
            dl = [d[0]] + d
            dr = d + [d[-1]]
        else:
            d = list(map(sub, d, map(rshift, map(add, s, s[1:] + [s[-1]]), rep1)))
            dl = [d[0]] + d[:-1]
            dr = d
        s = list(map(add, s, map(rshift, map(add, map(add, dl, dr), rep2), rep2)))
        details.append(d)
        cur = s

    details.reverse()
    out = chain(cur, *details)
    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    main()
