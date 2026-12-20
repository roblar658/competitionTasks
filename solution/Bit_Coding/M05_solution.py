import sys
from itertools import repeat
from operator import rshift


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    n = int(next(it))
    xs = list(map(int, it))
    s0 = sum(xs)
    if s0 == 0:
        sys.stdout.write(f"0 {n}\n")
        return

    m = (s0 // n).bit_length()
    lo = 0 if m < 2 else m - 2
    hi = 30 if m > 30 else m

    best_k = lo
    best_bits = 1 << 120
    for k in range(lo, hi + 1):
        if k == 0:
            total = n + s0
        else:
            total = n * (1 + k) + sum(map(rshift, xs, repeat(k)))
        if total < best_bits:
            best_bits = total
            best_k = k

    sys.stdout.write(f"{best_k} {best_bits}\n")


if __name__ == "__main__":
    main()
