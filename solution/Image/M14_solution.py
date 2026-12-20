import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    h = int(next(it))
    w = int(next(it))
    vals = list(map(int, it))

    str_lut = [str(i).encode("ascii") for i in range(256)] + [str(i).encode("ascii") for i in range(-255, 0)]

    prev = [0] * w
    out_lines = []
    out_append = out_lines.append
    sad = 0
    off = 0

    for _ in range(h):
        row = vals[off : off + w]
        off += w
        a = 0
        ul = 0
        row_s = [None] * w
        for c in range(w):
            x = row[c]
            b = prev[c]
            if a < b:
                pred = a if ul >= b else (b if ul <= a else a + b - ul)
            else:
                pred = b if ul >= a else (a if ul <= b else a + b - ul)
            e = x - pred
            sad += -e if e < 0 else e
            row_s[c] = str_lut[e]
            a = x
            ul = b
        out_append(b" ".join(row_s))
        prev = row

    out_append(str(sad).encode("ascii"))
    sys.stdout.buffer.write(b"\n".join(out_lines) + b"\n")


if __name__ == "__main__":
    main()
