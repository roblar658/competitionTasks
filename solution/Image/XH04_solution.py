import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    R = data[0]
    C = data[1]
    lam = data[2]
    grid = [data[3 + r * C : 3 + (r + 1) * C] for r in range(R)]
    cols = [[grid[r][c] for r in range(R)] for c in range(C)]

    # Bottom-up flat 1D packed-int DP with incremental Timsort median and tight loops
    sc1 = C
    sr2 = C * C
    sr1 = R * sr2
    dp = [0] * (R * sr1)
    _sum = sum

    for h in range(1, R + 1):
        for r1 in range(R - h + 1):
            r2 = r1 + h - 1
            base_r1r2 = r1 * sr1 + r2 * sr2
            col_seg = [cols[c][r1 : r2 + 1] for c in range(C)]

            err_mat = [[0] * C for _ in range(C)]
            for c1 in range(C):
                er = err_mat[c1]
                vals = col_seg[c1][:]
                vals.sort()
                m = h
                half = m >> 1
                er[c1] = _sum(vals[m - half :]) - _sum(vals[:half])
                for c2 in range(c1 + 1, C):
                    vals.extend(col_seg[c2])
                    vals.sort()
                    m += h
                    half = m >> 1
                    er[c2] = _sum(vals[m - half :]) - _sum(vals[:half])

            for w in range(1, C + 1):
                for c1 in range(C - w + 1):
                    c2 = c1 + w - 1
                    e = err_mat[c1][c2]
                    best = ((e + lam) << 9) | 1
                    if e > lam:
                        cc = c1 * sc1 + c2
                        if h > 1:
                            b1 = r1 * sr1 + cc
                            b2 = r2 * sr2 + cc
                            for rm in range(r1, r2):
                                cand = dp[b1 + rm * sr2] + dp[(rm + 1) * sr1 + b2]
                                if cand < best:
                                    best = cand
                        if w > 1:
                            b3 = base_r1r2 + c1 * sc1
                            b4 = base_r1r2 + c2
                            for cm in range(c1, c2):
                                cand = dp[b3 + cm] + dp[b4 + (cm + 1) * sc1]
                                if cand < best:
                                    best = cand
                    dp[base_r1r2 + c1 * sc1 + c2] = best

    ans = dp[(R - 1) * sr2 + (C - 1)]
    sys.stdout.write(f"{ans >> 9} {ans & 511}\n")


if __name__ == "__main__":
    solve()
