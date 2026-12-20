import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    out = bytearray()
    append = out.append
    for x in map(int, it):
        while x >= 128:
            append((x & 127) | 128)
            x >>= 7
        append(x)
    sys.stdout.buffer.write((out.hex(" ").upper() + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
