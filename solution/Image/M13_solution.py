import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    h = int(next(it))
    w = int(next(it))
    vals = list(map(int, it))

    str_lut = [str(i).encode("ascii") for i in range(256)]
    cost_lut = [i if i <= 128 else 256 - i for i in range(256)]

    prev = [0] * w
    out_lines = []
    out_append = out_lines.append
    total_cost = 0
    off = 0
    _abs = abs

    for _ in range(h):
        row = vals[off : off + w]
        off += w
        a = 0
        ul = 0
        row_s = [None] * w
        for c in range(w):
            x = row[c]
            b = prev[c]
            p = a + b - ul
            pa = _abs(p - a)
            pb = _abs(p - b)
            pc = _abs(p - ul)
            if pa <= pb and pa <= pc:
                pred = a
            elif pb <= pc:
                pred = b
            else:
                pred = ul
            res = (x - pred) & 255
            total_cost += cost_lut[res]
            row_s[c] = str_lut[res]
            a = x
            ul = b
        out_append(b" ".join(row_s))
        prev = row

    out_append(str(total_cost).encode("ascii"))
    sys.stdout.buffer.write(b"\n".join(out_lines) + b"\n")


if __name__ == "__main__":
    main()
