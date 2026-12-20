import sys
from itertools import repeat
from operator import add, mul, rshift, sub


def fwht_r4(a: list[int], bits: int) -> list[int]:
    if bits & 1:
        u = a[0::2]
        v = a[1::2]
        a = list(map(add, u, v)) + list(map(sub, u, v))
    for _ in range(bits >> 1):
        a0 = a[0::4]
        a1 = a[1::4]
        a2 = a[2::4]
        a3 = a[3::4]
        p0 = list(map(add, a0, a1))
        m0 = list(map(sub, a0, a1))
        p1 = list(map(add, a2, a3))
        m1 = list(map(sub, a2, a3))
        a = (
            list(map(add, p0, p1))
            + list(map(add, m0, m1))
            + list(map(sub, p0, p1))
            + list(map(sub, m0, m1))
        )
    return a


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    a = list(map(int, data[1 : 1 + n]))
    b = list(map(int, data[1 + n : 1 + 2 * n]))

    bits = n.bit_length() - 1
    a = fwht_r4(a, bits)
    b = fwht_r4(b, bits)
    c = list(map(mul, a, b))
    c = fwht_r4(c, bits)
    c = list(map(rshift, c, repeat(bits)))
    sys.stdout.write(" ".join(map(str, c)) + "\n")


if __name__ == "__main__":
    main()
