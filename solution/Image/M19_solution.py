import sys


def main() -> None:
    lines = sys.stdin.buffer.read().split()
    n = int(lines[0])
    rows = lines[1:]

    if n == 1:
        res = rows[0]
        sys.stdout.buffer.write(res + b"\n1 1\n")
        return

    lut2 = {}
    for a in (b"0", b"1"):
        for b in (b"0", b"1"):
            for c in (b"0", b"1"):
                for d in (b"0", b"1"):
                    k = a + b + c + d
                    lut2[k] = a if (a == b == c == d) else b"X" + k

    grid = [
        [lut2[rows[r][c : c + 2] + rows[r + 1][c : c + 2]] for c in range(0, n, 2)]
        for r in range(0, n, 2)
    ]

    sz = n >> 1
    while sz > 1:
        nxt = []
        for r in range(0, sz, 2):
            g0 = grid[r]
            g1 = grid[r + 1]
            row_out = []
            ro_app = row_out.append
            for c in range(0, sz, 2):
                nw = g0[c]
                ne = g0[c + 1]
                sw = g1[c]
                se = g1[c + 1]
                if nw == ne == sw == se and len(nw) == 1:
                    ro_app(nw)
                else:
                    ro_app(b"X" + nw + ne + sw + se)
            nxt.append(row_out)
        grid = nxt
        sz >>= 1

    res = grid[0][0]
    total = len(res)
    leaves = total - res.count(88)
    sys.stdout.buffer.write(res + f"\n{total} {leaves}\n".encode("ascii"))


if __name__ == "__main__":
    main()
