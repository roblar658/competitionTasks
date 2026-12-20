import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    vals = list(map(int, data[2 : 2 + n * n]))
    grid = [vals[r * n : (r + 1) * n] for r in range(n)]

    m = n
    for _ in range(levels):
        half = m >> 1
        for r in range(m):
            row = grid[r]
            ev = row[0:m:2]
            od = row[1:m:2]
            row[:half] = [(a + b) >> 1 for a, b in zip(ev, od)]
            row[half:m] = [a - b for a, b in zip(ev, od)]
        s_rows = [[(a + b) >> 1 for a, b in zip(grid[r << 1][:m], grid[(r << 1) | 1][:m])] for r in range(half)]
        d_rows = [[a - b for a, b in zip(grid[r << 1][:m], grid[(r << 1) | 1][:m])] for r in range(half)]
        for r in range(half):
            grid[r][:m] = s_rows[r]
            grid[half + r][:m] = d_rows[r]
        m = half

    sys.stdout.write("\n".join(" ".join(map(str, row)) for row in grid) + "\n")


if __name__ == "__main__":
    main()
