import sys
from itertools import islice


def main() -> None:
    tokens = sys.stdin.read().split()
    out: list[str] = []
    append = out.append
    zr = 0
    for t in islice(tokens, 1, None):
        if t == "0":
            zr += 1
        else:
            if zr:
                append(f"Z{zr}")
                zr = 0
            append(t)
    if zr:
        append(f"Z{zr}")
    sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
    main()
