import heapq
from math import sumprod
from operator import add, sub
import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    n = data[0]
    k_top = data[1]
    a = data[2 : 2 + n]

    # Exact Parseval energy: sum W[s]^2 == N * sum x[n]^2
    energy = n * sumprod(a, a)

    # Radix-4 Pease Hadamard FWHT (zero bit-reversal needed!)
    bits = n.bit_length() - 1
    q = n >> 2
    q2 = q << 1
    q3 = q + q2
    rem = bits
    while rem >= 2:
        a0 = a[:q]
        a1 = a[q:q2]
        a2 = a[q2:q3]
        a3 = a[q3:]
        t0 = list(map(add, a0, a2))
        t1 = list(map(sub, a0, a2))
        t2 = list(map(add, a1, a3))
        t3 = list(map(sub, a1, a3))
        a[0::4] = map(add, t0, t2)
        a[1::4] = map(sub, t0, t2)
        a[2::4] = map(add, t1, t3)
        a[3::4] = map(sub, t1, t3)
        rem -= 2

    if rem == 1:
        half = n >> 1
        u = a[:half]
        v = a[half:]
        a[0::2] = map(add, u, v)
        a[1::2] = map(sub, u, v)

    # Lazy Inverse-Gray Top-K: avoid permuting all N elements when K << N
    abs_h = list(map(abs, a))
    top_vals = heapq.nlargest(k_top, abs_h)
    thresh = top_vals[-1]

    # Fast 16-bit bit-reversal table (byte-lookup)
    rev_byte = (
        0, 128, 64, 192, 32, 160, 96, 224, 16, 144, 80, 208, 48, 176, 112, 240,
        8, 136, 72, 200, 40, 168, 104, 232, 24, 152, 88, 216, 56, 184, 120, 248,
        4, 132, 68, 196, 36, 164, 100, 228, 20, 148, 84, 212, 52, 180, 116, 244,
        12, 140, 76, 204, 44, 172, 108, 236, 28, 156, 92, 220, 60, 188, 124, 252,
        2, 130, 66, 194, 34, 162, 98, 226, 18, 146, 82, 210, 50, 178, 114, 242,
        10, 138, 74, 202, 42, 170, 106, 234, 26, 154, 90, 218, 58, 186, 122, 250,
        6, 134, 70, 198, 38, 166, 102, 230, 22, 150, 86, 214, 54, 182, 118, 246,
        14, 142, 78, 206, 46, 174, 110, 238, 30, 158, 94, 222, 62, 190, 126, 254,
        1, 129, 65, 193, 33, 161, 97, 225, 17, 145, 81, 209, 49, 177, 113, 241,
        9, 137, 73, 201, 41, 169, 105, 233, 25, 153, 89, 217, 57, 185, 121, 249,
        5, 133, 69, 197, 37, 165, 101, 229, 21, 149, 85, 213, 53, 181, 117, 245,
        13, 141, 77, 205, 45, 173, 109, 237, 29, 157, 93, 221, 61, 189, 125, 253,
        3, 131, 67, 195, 35, 163, 99, 227, 19, 147, 83, 211, 51, 179, 115, 243,
        11, 139, 75, 203, 43, 171, 107, 235, 27, 155, 91, 219, 59, 187, 123, 251,
        7, 135, 71, 199, 39, 167, 103, 231, 23, 151, 87, 215, 55, 183, 119, 247,
        15, 143, 79, 207, 47, 175, 111, 239, 31, 159, 95, 223, 63, 191, 127, 255,
    )
    shift = 16 - bits

    def h_to_seq(h: int) -> int:
        g = ((rev_byte[h & 255] << 8) | rev_byte[h >> 8]) >> shift
        g ^= g >> 8
        g ^= g >> 4
        g ^= g >> 2
        g ^= g >> 1
        return g

    def seq_to_h(s: int) -> int:
        g = s ^ (s >> 1)
        return ((rev_byte[g & 255] << 8) | rev_byte[g >> 8]) >> shift

    strict = []
    ties_h = []
    for h, v in enumerate(abs_h):
        if v > thresh:
            strict.append((-v, h_to_seq(h)))
        elif v == thresh:
            ties_h.append(h)

    strict.sort()
    ans = [s for _, s in strict]
    need = k_top - len(ans)
    if need > 0:
        if len(ties_h) <= 256:
            tie_s = sorted(h_to_seq(h) for h in ties_h)
            ans.extend(tie_s[:need])
        else:
            for s in range(n):
                if abs_h[seq_to_h(s)] == thresh:
                    ans.append(s)
                    need -= 1
                    if need == 0:
                        break

    sys.stdout.write(f"{energy}\n{' '.join(map(str, ans))}\n")


if __name__ == "__main__":
    solve()
