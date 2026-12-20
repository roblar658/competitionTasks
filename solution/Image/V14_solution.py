from itertools import islice
import sys


def solve() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return

    n = int(tokens[0])
    c_leaf = int(tokens[1])
    c_split = int(tokens[2])

    if n == 1:
        sys.stdout.write(f"{c_leaf} 1\n")
        return

    to_int = {str(i).encode(): i for i in range(256)}
    try:
        pix = list(map(to_int.__getitem__, islice(tokens, 3, 3 + n * n)))
    except KeyError:
        pix = list(map(int, islice(tokens, 3, 3 + n * n)))

    # Bottom-up iterative flat arrays starting at 2x2 blocks
    m = n >> 1
    num = m * m
    s1_arr = [0] * num
    s2_arr = [0] * num
    cost_arr = [0] * num
    leaf_arr = [1] * num

    split_cost_2 = c_split + (c_leaf << 2)
    dst = 0
    for r in range(0, n, 2):
        row0 = r * n
        row1 = row0 + n
        for c in range(0, n, 2):
            a = pix[row0 + c]
            b = pix[row0 + c + 1]
            d = pix[row1 + c]
            e = pix[row1 + c + 1]
            s1 = a + b + d + e
            s2 = a * a + b * b + d * d + e * e
            v = (s1 + 2) >> 2
            lc = c_leaf + s2 + v * ((v << 2) - (s1 << 1))
            s1_arr[dst] = s1
            s2_arr[dst] = s2
            if lc <= split_cost_2:
                cost_arr[dst] = lc
            else:
                cost_arr[dst] = split_cost_2
                leaf_arr[dst] = 4
            dst += 1

    shift = 2
    while m > 1:
        shift += 2
        half_k = 1 << (shift - 1)
        dst = 0
        for r in range(0, m, 2):
            r0 = r * m
            r1 = r0 + m
            for c in range(0, m, 2):
                i0 = r0 + c
                i1 = i0 + 1
                i2 = r1 + c
                i3 = i2 + 1
                s1 = s1_arr[i0] + s1_arr[i1] + s1_arr[i2] + s1_arr[i3]
                s2 = s2_arr[i0] + s2_arr[i1] + s2_arr[i2] + s2_arr[i3]
                v = (s1 + half_k) >> shift
                lc = c_leaf + s2 + v * ((v << shift) - (s1 << 1))
                sc = c_split + cost_arr[i0] + cost_arr[i1] + cost_arr[i2] + cost_arr[i3]
                s1_arr[dst] = s1
                s2_arr[dst] = s2
                if lc <= sc:
                    cost_arr[dst] = lc
                    leaf_arr[dst] = 1
                else:
                    cost_arr[dst] = sc
                    leaf_arr[dst] = leaf_arr[i0] + leaf_arr[i1] + leaf_arr[i2] + leaf_arr[i3]
                dst += 1
        m >>= 1

    sys.stdout.write(f"{cost_arr[0]} {leaf_arr[0]}\n")


if __name__ == "__main__":
    solve()
