import sys

def solve():
    lines = sys.stdin.read().splitlines()
    hdr = lines[0].split()
    mode = hdr[0]
    rows = int(hdr[1])

    out_lines = []
    append = out_lines.append
    if mode == "FWD":
        for i in range(1, rows + 1):
            vals = list(map(int, lines[i].split()))
            append(" ".join(
                f"{(r + (g << 1) + b) >> 2} {b - g} {r - g}"
                for r, g, b in zip(vals[0::3], vals[1::3], vals[2::3])
            ))
    else:
        for i in range(1, rows + 1):
            vals = list(map(int, lines[i].split()))
            row = []
            r_app = row.append
            for y, u, v in zip(vals[0::3], vals[1::3], vals[2::3]):
                g = y - ((u + v) >> 2)
                r_app(f"{v + g} {g} {u + g}")
            append(" ".join(row))
    sys.stdout.write("\n".join(out_lines) + "\n")

if __name__ == "__main__":
    solve()
