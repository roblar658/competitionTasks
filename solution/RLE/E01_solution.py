import sys
from itertools import chain, compress
from operator import ne, sub


def main() -> None:
    s = sys.stdin.buffer.read().strip().decode("ascii")
    n = len(s)
    if not n:
        sys.stdout.write("\n")
        return
    it = iter(s)
    next(it)
    idx = [0, *compress(range(1, n), map(ne, s, it)), n]
    it2 = iter(idx)
    next(it2)
    lens = map(str, map(sub, it2, idx))
    chars = map(s.__getitem__, idx)
    sys.stdout.write("".join(chain.from_iterable(zip(lens, chars))) + "\n")


if __name__ == "__main__":
    main()
