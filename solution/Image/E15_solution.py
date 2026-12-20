import sys


def main() -> None:
    it = map(int, sys.stdin.buffer.read().split())
    next(it)
    k = next(it)
    table = bytes(49 if (p >> k) & 1 else 48 for p in range(256))
    bits = bytes(it).translate(table)
    runs = 1 + bits.count(b"01") + bits.count(b"10")
    sys.stdout.buffer.write(bits + f"\n{runs}\n".encode("ascii"))


if __name__ == "__main__":
    main()
