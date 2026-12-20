import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    r = int(data[0])
    c = int(data[1])
    vals = list(map(int, data[2 : 2 + r * c]))

    e_r = (r + 1) >> 1
    o_r = r >> 1
    s_rows = [vals[i * c : (i + 1) * c] for i in range(e_r)]
    d_rows = [vals[(e_r + i) * c : (e_r + i + 1) * c] for i in range(o_r)]

    for i in range(e_r):
        dl = d_rows[0] if i == 0 else d_rows[i - 1]
        dr = d_rows[i] if i < o_r else d_rows[o_r - 1]
        s_rows[i] = [sv - ((a + b + 2) >> 2) for sv, a, b in zip(s_rows[i], dl, dr)]

    for i in range(o_r):
        sr = s_rows[i + 1] if i + 1 < e_r else s_rows[e_r - 1]
        d_rows[i] = [dv + ((a + b) >> 1) for dv, a, b in zip(d_rows[i], s_rows[i], sr)]

    grid = [None] * r
    grid[0::2] = s_rows
    grid[1::2] = d_rows

    e_c = (c + 1) >> 1
    odd_c = c & 1
    out_lines = []
    for row in grid:
        s = row[:e_c]
        d = row[e_c:]
        if odd_c:
            dl = [d[0]] + d
            dr = d + [d[-1]]
            s = [sv - ((a + b + 2) >> 2) for sv, a, b in zip(s, dl, dr)]
            d = [dv + ((sl + sr) >> 1) for dv, sl, sr in zip(d, s, s[1:])]
        else:
            dl = [d[0]] + d[:-1]
            dr = d
            s = [sv - ((a + b + 2) >> 2) for sv, a, b in zip(s, dl, dr)]
            d = [dv + ((sl + sr) >> 1) for dv, sl, sr in zip(d, s, s[1:] + [s[-1]])]
        rec = [0] * c
        rec[0::2] = s
        rec[1::2] = d
        out_lines.append(" ".join(map(str, rec)))

    sys.stdout.write("\n".join(out_lines) + "\n")


if __name__ == "__main__":
    main()
