import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    out = [(b := bin(x)[2:]).zfill(len(b) * 2 - 1) for x in map(int, it)]
    sys.stdout.write("".join(out) + "\n")


if __name__ == "__main__":
    main()
