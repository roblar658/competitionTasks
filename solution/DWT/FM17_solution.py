import sys
from itertools import repeat
from operator import add, rshift, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    r = int(data[0])
    c = int(data[1])
    vals = list(map(int, data[2 : 2 + r * c]))

    rep1 = repeat(1)
    rep2 = repeat(2)
    odd_c = c & 1

    # 1. Row-wise 1D Le Gall 5/3 lifting
    grid = []
    for i in range(r):
        row = vals[i * c : (i + 1) * c]
        s = row[0::2]
        d = row[1::2]
        if odd_c:
            d = list(map(sub, d, map(rshift, map(add, s[:-1], s[1:]), rep1)))
            dl = [d[0]] + d
            dr = d + [d[-1]]
        else:
            d = list(map(sub, d, map(rshift, map(add, s, s[1:] + [s[-1]]), rep1)))
            dl = [d[0]] + d[:-1]
            dr = d
        s = list(map(add, s, map(rshift, map(add, map(add, dl, dr), rep2), rep2)))
        grid.append(s + d)

    # 2. Column-wise 1D Le Gall 5/3 directly on row vectors (ZERO transpose!)
    s_rows = grid[0::2]
    d_rows = grid[1::2]
    e_r = len(s_rows)
    o_r = len(d_rows)

    for i in range(o_r):
        sr = s_rows[i + 1] if i + 1 < e_r else s_rows[e_r - 1]
        d_rows[i] = list(map(sub, d_rows[i], map(rshift, map(add, s_rows[i], sr), rep1)))

    for i in range(e_r):
        dl = d_rows[0] if i == 0 else d_rows[i - 1]
        dr = d_rows[i] if i < o_r else d_rows[o_r - 1]
        s_rows[i] = list(map(add, s_rows[i], map(rshift, map(add, map(add, dl, dr), rep2), rep2)))

    out_rows = s_rows + d_rows
    sys.stdout.write("\n".join(" ".join(map(str, row)) for row in out_rows) + "\n")


if __name__ == "__main__":
    main()
