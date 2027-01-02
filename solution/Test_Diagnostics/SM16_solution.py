import sys
from itertools import islice
from math import expm1, log1p


def solve():
    toks = sys.stdin.buffer.read().split()
    m = int(toks[0])
    alpha = float(toks[1])

    # 256-bucket counting/bucket sort over [0, 1] with localized append + O(1) bucket skipping
    nb = 256
    buckets = [[] for _ in range(nb + 1)]
    b_app = [b.append for b in buckets]
    scale = float(nb)
    _int = int
    r_naive = 0
    bonf_thr = alpha / m
    r_bonf = 0
    for x in map(float, islice(toks, 2, 2 + m)):
        if x <= alpha:
            r_naive += 1
            if x <= bonf_thr:
                r_bonf += 1
        b_app[_int(x * scale)](x)

    # Sort each non-empty bucket in C and compute prefix rank boundaries
    starts = [0] * (nb + 1)
    acc = 0
    for b in range(nb + 1):
        starts[b] = acc
        bk = buckets[b]
        if bk:
            bk.sort()
            acc += len(bk)

    # Holm-Bonferroni: scan forward from rank r_bonf
    r_holm = r_naive
    if r_bonf < r_naive:
        found = False
        for b in range(nb + 1):
            bk = buckets[b]
            if not bk:
                continue
            s = starts[b]
            e = s + len(bk)
            if e <= r_bonf:
                continue
            start_j = r_bonf - s if r_bonf > s else 0
            for j in range(start_j, len(bk)):
                rank0 = s + j
                if rank0 >= r_naive:
                    found = True
                    break
                if bk[j] > alpha / (m - rank0):
                    r_holm = rank0
                    found = True
                    break
            if found:
                break

    # Backward pass across buckets for r_bh, min_q, med_q, max_rej_q with O(1) bucket lower-bound skip
    mid = (m + 1) >> 1
    r_bh = 0
    cur_min = 1.0
    med_q = 1.0
    max_rej_q = 0.0
    mf = float(m)

    for b in range(nb, -1, -1):
        bk = buckets[b]
        if not bk:
            continue
        s = starts[b]  # 0-based start rank -> 1-based rank is s+1 .. s+len(bk)
        ln = len(bk)
        end_r = s + ln
        # Can we skip scanning this entire bucket?
        # Need to scan if: contains mid, OR r_bh not yet found and start_r <= r_naive, OR lower bound bk[0]*m/end_r < cur_min
        contains_mid = s < mid <= end_r
        need_bh = (r_bh == 0) and (s < r_naive)
        if (not contains_mid) and (not need_bh) and (bk[0] * (mf / end_r) >= cur_min):
            continue
        for j in range(ln - 1, -1, -1):
            rank = s + j + 1
            pv = bk[j]
            qv = (mf / rank) * pv
            if qv < cur_min:
                cur_min = qv
            if r_bh == 0 and rank <= r_naive and pv <= (rank / mf) * alpha:
                r_bh = rank
                max_rej_q = cur_min
            if rank == mid:
                med_q = cur_min

    min_q = cur_min
    fwer = -expm1(m * log1p(-alpha))

    sys.stdout.write(
        f"{fwer:.6f}\n"
        f"{r_naive} {r_bonf} {r_holm} {r_bh}\n"
        f"{min_q:.6f} {med_q:.6f} {max_rej_q:.6f}\n"
    )


if __name__ == "__main__":
    solve()
