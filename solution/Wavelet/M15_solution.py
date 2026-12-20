import sys
from itertools import chain, repeat
from operator import add, rshift, sub


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    k = int(next(it))
    cur = list(map(int, it))
    tails = []
    for _ in range(k):
        evens = cur[0::2]
        odds = cur[1::2]
        d = list(map(sub, odds, evens))
        cur = list(map(add, evens, map(rshift, d, repeat(1))))
        tails.append(d)
    tails.reverse()
    sys.stdout.write(" ".join(map(str, chain(cur, *tails))) + "\n")


if __name__ == "__main__":
    main()
