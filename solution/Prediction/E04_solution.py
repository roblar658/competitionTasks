import sys
from itertools import accumulate


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    out = " ".join(map(str, accumulate(map(int, it))))
    sys.stdout.buffer.write((out + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
