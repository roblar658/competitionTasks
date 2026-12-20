import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    vals = list(map(int, data[2 : 2 + n * n]))
    grid = [vals[r * n : (r + 1) * n] for r in range(n)]

    m = n >> (levels - 1)
    for _ in range(levels):
        half = m >> 1
        out_rows = [None] * m
        for r in range(half):
            sr = grid[r][:m]
            dr = grid[half + r][:m]
            od = [sv - (dv >> 1) for sv, dv in zip(sr, dr)]
            out_rows[r << 1] = [ov + dv for ov, dv in zip(od, dr)]
            out_rows[(r << 1) | 1] = od
        for r in range(m):
            row_m = out_rows[r]
            s = row_m[:half]
            d = row_m[half:]
            od = [sv - (dv >> 1) for sv, dv in zip(s, d)]
            rec = grid[r]
            rec[1:m:2] = od
            rec[0:m:2] = [ov + dv for ov, dv in zip(od, d)]
        m <<= 1

    sys.stdout.write("\n".join(" ".join(map(str, row)) for row in grid) + "\n")


if __name__ == "__main__":
    main()
