import cmath
import math
import sys
from itertools import repeat
from operator import add, mul, sub


def fft_1d_batch(rows, n, w_table):
    """Vectorized 1D Stockham FFT applied simultaneously to each row (list of lists of length n)."""
    # Actually transpose-free: rows is a list of R lists of length C, or a flat list of R*C!
    # Wait: operate on a flat list of R*C where each row has length n = C:
    # Even better: store as n lists of length R (column-major)! Then every butterfly is a single C map() of length R!
    b = [None] * n
    half = n >> 1
    l = 1
    m = half
    while l < n:
        step = m << 1
        for k in range(l):
            base = k * step
            dst = k * m
            w = w_table[k * m]
            if k == 0:
                for j in range(m):
                    u = rows[base + j]
                    v = rows[base + m + j]
                    b[dst + j] = list(map(add, u, v))
                    b[dst + half + j] = list(map(sub, u, v))
            else:
                wr = repeat(w)
                for j in range(m):
                    u = rows[base + j]
                    v = list(map(mul, rows[base + m + j], wr))
                    b[dst + j] = list(map(add, u, v))
                    b[dst + half + j] = list(map(sub, u, v))
        rows, b = b, rows
        l <<= 1
        m >>= 1
    return rows


def make_twiddles(n, sign):
    half = n >> 1
    rect = cmath.rect
    step = sign * 2.0 * math.pi / n
    return [rect(1.0, k * step) for k in range(half)]


def solve() -> None:
    nums = list(map(int, sys.stdin.buffer.read().split()))
    if not nums:
        return
    R, C = nums[0], nums[1]
    n = R * C
    A = nums[2 : 2 + n]
    B = nums[2 + n : 2 + 2 * n]

    # Pack Z = A + 1j * B as C columns of length R
    cols = [list(map(complex, A[j::C], B[j::C])) for j in range(C)]

    wC_fwd = make_twiddles(C, -1.0)
    wR_fwd = make_twiddles(R, -1.0)
    wC_inv = make_twiddles(C, 1.0)
    wR_inv = make_twiddles(R, 1.0)

    # 1. Row FFTs (across the C columns, vectorized over R rows)
    cols = fft_1d_batch(cols, C, wC_fwd)

    # 2. Transpose to R rows of length C and do Column FFTs (vectorized over C cols)
    rows = [list(x) for x in zip(*cols)]
    rows = fft_1d_batch(rows, R, wR_fwd)

    # 3. Extract conj(FA[r, c]) * FB[r, c] from Z = FA + 1j * FB:
    #    FA[r,c] = (Z[r,c] + conj(Z[-r,-c])) / 2
    #    FB[r,c] = (Z[r,c] - conj(Z[-r,-c])) / (2j)
    #    conj(FA) * FB = (conj(Z[r,c]) + Z[-r,-c]) * (Z[r,c] - conj(Z[-r,-c])) / (4j)
    #    Drop constant 1/4 since we scale by 1/(4*R*C) at the end!
    #    Wait: keep exact 1/(4*R*C) scale!
    prod_rows = [None] * R
    for r in range(R):
        nr = (R - r) & (R - 1)
        zr = rows[r]
        znr = rows[nr]
        # Z[-r, -c] in order c = 0, 1, ..., C-1 is [znr[0], znr[C-1], ..., znr[1]]
        znr_rev = [znr[0]] + znr[C - 1 : 0 : -1]
        out_r = [
            -0.25j * (z.conjugate() + zneg) * (z - zneg.conjugate())
            for z, zneg in zip(zr, znr_rev)
        ]
        prod_rows[r] = out_r

    # 4. Inverse 2D FFT
    prod_rows = fft_1d_batch(prod_rows, R, wR_inv)
    prod_cols = [list(x) for x in zip(*prod_rows)]
    prod_cols = fft_1d_batch(prod_cols, C, wC_inv)

    # prod_cols[c][r] is R*C * corr[r][c]
    best_val = -1e300
    best_r = 0
    best_c = 0
    for c in range(C):
        col_re = [z.real for z in prod_cols[c]]
        mval = max(col_re)
        if mval > best_val:
            best_val = mval
            best_c = c
            best_r = col_re.index(mval)

    print(f"{best_r} {best_c} {round(best_val / n)}")


if __name__ == "__main__":
    solve()
