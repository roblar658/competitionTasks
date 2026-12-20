import sys
from collections import deque

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    h = int(data[1])
    x = list(map(int, data[2:2 + n]))

    max_w = min((max(x) - min(x)).bit_length(), h)
    # Build Sparse Table for O(1) range min/max using C-level map(min/max)
    st_min = [x]
    st_max = [x]
    step = 1
    while (step << 1) <= n:
        prev_mn = st_min[-1]
        prev_mx = st_max[-1]
        st_min.append(list(map(min, prev_mn[:-step], prev_mn[step:])))
        st_max.append(list(map(max, prev_mx[:-step], prev_mx[step:])))
        step <<= 1
    logs = [0] * (n + 1)
    for length in range(2, n + 1):
        logs[length] = length.bit_length() - 1

    dp = [0] * (n + 1)
    h_shift = h << 12
    run_start = 0
    best_w0 = 0

    left = [0] * (max_w + 1)
    lim = [(1 << w) - 1 for w in range(max_w + 1)]
    cost_dq = [deque() for _ in range(max_w + 1)]

    for i in range(1, n + 1):
        j_new = i - 1
        dp_j = dp[j_new]

        if i == 1 or x[j_new] != x[j_new - 1]:
            run_start = j_new
            best_w0 = dp_j
        elif dp_j < best_w0:
            best_w0 = dp_j
        best = best_w0 + h_shift + 1

        prev_lw = run_start
        for w in range(1, max_w + 1):
            lw = left[w]
            lm = lim[w]
            while lw < j_new:
                k = logs[i - lw]
                rmn = st_min[k][lw]
                t = st_min[k][i - (1 << k)]
                if t < rmn:
                    rmn = t
                rmx = st_max[k][lw]
                t = st_max[k][i - (1 << k)]
                if t > rmx:
                    rmx = t
                if rmx - rmn <= lm:
                    break
                lw += 1
            left[w] = lw

            cd = cost_dq[w]
            key = dp_j - ((j_new * w) << 12)
            while cd and cd[-1][1] >= key:
                cd.pop()
            cd.append((j_new, key))
            while cd[0][0] < lw:
                cd.popleft()

            if lw < prev_lw:
                cand = cd[0][1] + h_shift + ((i * w) << 12) + 1
                if cand < best:
                    best = cand
                prev_lw = lw

        dp[i] = best

    ans = dp[n]
    sys.stdout.write(f"{ans >> 12} {ans & 4095}\n")

if __name__ == "__main__":
    solve()
