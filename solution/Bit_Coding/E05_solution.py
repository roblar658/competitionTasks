import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    out = [str(x * 2 if x >= 0 else -2 * x - 1) for x in map(int, it)]
    sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
    main()
