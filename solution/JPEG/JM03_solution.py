import sys
from itertools import accumulate, chain, repeat
from operator import add, and_, sub


def solve() -> None:
    nums = list(map(int, sys.stdin.buffer.read().split()))
    n = nums[0]
    q = nums[1]
    w = nums[2]
    L = nums[3:15]
    rs = nums[15 : 15 + q]
    dc = nums[15 + q :: 2]
    ac = nums[16 + q :: 2]

    cost = [0] * 4096
    cost[0] = L[0]
    for s in range(1, 12):
        c = L[s] + s
        lo = 1 << (s - 1)
        hi = 1 << s
        if hi > 2047:
            hi = 2047
        for d in range(lo, hi):
            cost[d] = c
            cost[4096 - d] = c

    cost_get = cost.__getitem__
    reset_dc = list(map(cost_get, dc))
    cont_dc = list(map(cost_get, chain((dc[0],), map(sub, dc[1:], dc[:-1]))))

    P = [0]
    P.extend(accumulate(map(add, cont_dc, ac)))
    delta = list(map(sub, reset_dc, cont_dc))

    # Telescoping representation:
    # total_stream_bits(R) = P[N] + 16*(m-1) + sum(delta[::R]) + sum(pad_mod8)
    # Compact 1-byte arrays P8, B8 (50 KB each) for cache-friendly slicing
    rep7 = repeat(7)
    p8 = bytes(map(and_, P, rep7))
    b8 = bytes(map(and_, map(sub, delta, P), rep7))
    pad = tuple((-x) & 7 for x in range(16))
    pad_get = pad.__getitem__

    pn = P[n]
    p8_n = p8[n]
    single_bits = (pn + 7) & -8

    best_obj = 1 << 62
    best_tie = n + 2
    best_r = 0
    best_bits = 0
    ans_bits = [0] * q

    for idx, r in enumerate(rs):
        if r == 0:
            bits = single_bits
            obj = bits + w * n
            tie = n + 1
        elif r >= n:
            bits = single_bits
            obj = bits + w * r
            tie = r
        else:
            last_s = ((n - 1) // r) * r
            m1 = last_s // r
            if m1 == 1:
                bits = pn + 16 + delta[r] + pad[p8[r]] + pad[p8_n + b8[r]]
            elif m1 == 2:
                r2 = r + r
                bits = (
                    pn
                    + 32
                    + delta[r]
                    + delta[r2]
                    + pad[p8[r]]
                    + pad[p8[r2] + b8[r]]
                    + pad[p8_n + b8[r2]]
                )
            else:
                pad_sum = (
                    sum(map(pad_get, map(add, p8[r : last_s + 1 : r], b8[:last_s:r])))
                    + pad[p8_n + b8[last_s]]
                )
                bits = pn + (m1 << 4) + sum(delta[::r]) + pad_sum
            obj = bits + w * r
            tie = r

        ans_bits[idx] = bits
        if obj < best_obj or (obj == best_obj and tie < best_tie):
            best_obj = obj
            best_tie = tie
            best_r = r
            best_bits = bits

    sys.stdout.write(f"{best_r} {best_obj} {best_bits}\n" + " ".join(map(str, ans_bits)) + "\n")


if __name__ == "__main__":
    solve()
