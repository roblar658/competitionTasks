import sys
from itertools import chain
from operator import xor


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    a = list(map(int, it))
    b = list(map(xor, a, chain((0,), a)))
    total_ones = sum(map(int.bit_count, b))
    sys.stdout.buffer.write(f"{' '.join(map(str, b))}\n{total_ones}\n".encode("ascii"))


if __name__ == "__main__":
    main()
