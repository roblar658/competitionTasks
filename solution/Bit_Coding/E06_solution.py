import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    out = [str(-((z + 1) >> 1) if z & 1 else z >> 1) for z in map(int, it)]
    sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
    main()
