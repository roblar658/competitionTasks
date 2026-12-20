from operator import add, mul, sub
import sys


def solve() -> None:
    nums = list(map(int, sys.stdin.buffer.read().split()))
    if not nums:
        return
    n = nums[0]
    m = 1 + (n << 1)
    end = m + (n << 1)
    a = nums[1:m:2]
    b = nums[2:m:2]
    c = nums[m:end:2]
    d = nums[m + 1:end:2]

    re = list(map(sub, map(mul, a, c), map(mul, b, d)))
    im = list(map(add, map(mul, a, d), map(mul, b, c)))
    energy = sum(map(mul, re, re)) + sum(map(mul, im, im))
    lines = map("{} {}".format, re, im)
    sys.stdout.write(f"{energy}\n" + "\n".join(lines) + "\n")


if __name__ == "__main__":
    solve()
