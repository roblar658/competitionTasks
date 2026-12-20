import sys
from itertools import chain
from operator import sub


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    a = list(map(int, it))
    out = " ".join(map(str, map(sub, a, chain((0,), a))))
    sys.stdout.buffer.write((out + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
