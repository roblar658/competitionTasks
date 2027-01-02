import sys


def solve():
    it = map(int, sys.stdin.buffer.read().split())
    k = next(it)

    tot_a = 0
    tot_b = 0
    tot_c = 0
    tot_d = 0
    mh_num = 0.0
    mh_den = 0.0
    pos = 0
    neg = 0
    min_rd = 2.0
    max_rd = -2.0

    for a, b, c, d in zip(it, it, it, it):
        tot_a += a
        tot_b += b
        tot_c += c
        tot_d += d

        na = a + b
        nb = c + d
        inv_n = 1.0 / (na + nb)
        ad = a * d
        bc = b * c
        mh_num += ad * inv_n
        mh_den += bc * inv_n

        diff = ad - bc
        if diff > 0:
            pos += 1
        elif diff < 0:
            neg += 1

        rd = diff / (na * nb)
        if rd < min_rd:
            min_rd = rd
        if rd > max_rd:
            max_rd = rd

    pool_diff = tot_a * tot_d - tot_b * tot_c
    rd_pool = pool_diff / ((tot_a + tot_b) * (tot_c + tot_d))
    if rd_pool == 0.0:
        rd_pool = 0.0
    if min_rd == 0.0:
        min_rd = 0.0
    if max_rd == 0.0:
        max_rd = 0.0

    paradox = (pos == k and pool_diff < 0) or (neg == k and pool_diff > 0)
    or_mh = mh_num / mh_den

    sys.stdout.write(
        f"{'PARADOX' if paradox else 'CONSISTENT'}\n"
        f"{rd_pool:.4f} {min_rd:.4f} {max_rd:.4f}\n"
        f"{or_mh:.4f} {pos} {neg}\n"
    )


if __name__ == "__main__":
    solve()
