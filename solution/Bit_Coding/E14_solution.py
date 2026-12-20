import sys


def main() -> None:
    it = map(int, sys.stdin.buffer.read().split())
    n = next(it)
    mx = max(it)
    b = mx.bit_length() or 1
    p = (n * b + 7) >> 3
    s = (n << 2) - p
    sys.stdout.write(f"{b} {p} {s}\n")


if __name__ == "__main__":
    main()
