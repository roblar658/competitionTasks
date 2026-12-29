import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    N = data[0]
    A = data[1]
    S_max = data[2]
    H_dht = data[3]

    # Prefix sums per symbol: pref[a][i] = sum_{b=1..i} cnt[b][a]
    pref = [[0] * (N + 1) for _ in range(A)]
    nz_block = [0] * (N + 1)
    idx = 4
    for i in range(1, N + 1):
        any_nz = 0
        for a in range(A):
            v = data[idx]
            idx += 1
            if v:
                any_nz = 1
            pref[a][i] = pref[a][i - 1] + v
        nz_block[i] = any_nz

    # Prefix and suffix nonzero flags
    pref_has_nz = [0] * (N + 1)
    for i in range(1, N + 1):
        pref_has_nz[i] = pref_has_nz[i - 1] | nz_block[i]

    INF = 1 << 60

    def huff_cost_freqs(arr: list[int]) -> int:
        m = len(arr)
        if m == 0:
            return 0
        if m == 1:
            return arr[0]
        if m == 2:
            return arr[0] + arr[1]
        arr.sort()
        if m == 3:
            return 2 * (arr[0] + arr[1]) + arr[2]
        arr.append(INF)
        q = []
        i = 0
        j = 0
        qlen = 0
        tot = 0
        for _ in range(m - 1):
            ai = arr[i]
            if j < qlen and q[j] < ai:
                x = q[j]
                j += 1
            else:
                x = ai
                i += 1
            ai = arr[i]
            if j < qlen and q[j] < ai:
                y = q[j]
                j += 1
            else:
                y = ai
                i += 1
            s = x + y
            tot += s
            q.append(s)
            qlen += 1
        return tot

    # Single-block lower bound base_lb[i] = sum_{j=1..i} data_cost(j, j)
    base_lb = [0] * (N + 1)
    for i in range(1, N + 1):
        arr = []
        for a in range(A):
            v = pref[a][i] - pref[a][i - 1]
            if v:
                arr.append(v)
        base_lb[i] = base_lb[i - 1] + huff_cost_freqs(arr)

    # Cached regret(l, r) = cost(l, r) - (base_lb[r] - base_lb[l - 1])
    # Flat table size (N+1)*(N+1) initialized to -1
    stride = N + 1
    reg_cache = [-1] * (stride * stride)

    def get_regret(l: int, r: int) -> int:
        key = l * stride + r
        val = reg_cache[key]
        if val != -1:
            return val
        lm1 = l - 1
        arr = []
        for a in range(A):
            pa = pref[a]
            v = pa[r] - pa[lm1]
            if v:
                arr.append(v)
        m = len(arr)
        dc = huff_cost_freqs(arr)
        res = H_dht + (m << 3) + dc - (base_lb[r] - base_lb[lm1])
        reg_cache[key] = res
        return res

    single_regret = get_regret(1, N)
    single_cost = single_regret + base_lb[N]
    K_lim = S_max if S_max < N else N

    if K_lim == 1 or (H_dht > 0 and 2 * H_dht >= single_regret):
        sys.stdout.write(f"{single_cost} 1 {single_cost}\n{N}\n")
        return

    # Fast coarse-grid + coordinate-descent heuristic to get tight upper bound R_UB
    R_UB = single_regret
    if N > 40:
        step = max(2, N // 32)
        pts = [0] + list(range(step, N, step)) + [N]
        P = len(pts) - 1
        # Coarse DP over pts
        cdp = [[INF] * (P + 1) for _ in range(K_lim + 1)]
        cpar = [[0] * (P + 1) for _ in range(K_lim + 1)]
        cdp[0][0] = 0
        for s in range(1, K_lim + 1):
            prev = cdp[s - 1]
            cur = cdp[s]
            par = cpar[s]
            for j in range(s, P + 1):
                rj = pts[j]
                best = INF
                bi = 0
                for i in range(s - 1, j):
                    pi = prev[i]
                    if pi >= best:
                        continue
                    v = pi + get_regret(pts[i] + 1, rj)
                    if v < best:
                        best = v
                        bi = i
                cur[j] = best
                par[j] = bi
        # Extract best coarse partition and locally refine boundaries
        best_ck = 1
        best_cv = cdp[1][P]
        for s in range(2, K_lim + 1):
            if cdp[s][P] < best_cv:
                best_cv = cdp[s][P]
                best_ck = s
        if best_cv < R_UB:
            R_UB = best_cv
        if best_ck >= 2:
            ends = [0] * best_ck
            cur_p = P
            for s in range(best_ck, 0, -1):
                ends[s - 1] = pts[cur_p]
                cur_p = cpar[s][cur_p]
            # 2 passes of local boundary refinement
            for _ in range(2):
                improved = False
                for p in range(best_ck - 1):
                    lo = (ends[p - 1] if p > 0 else 0) + 1
                    hi = ends[p + 1] - 1
                    e_old = ends[p]
                    l_seg = (ends[p - 1] if p > 0 else 0) + 1
                    r_seg = ends[p + 1]
                    best_e = e_old
                    best_pair = get_regret(l_seg, e_old) + get_regret(e_old + 1, r_seg)
                    w_lo = max(lo, e_old - step)
                    w_hi = min(hi, e_old + step)
                    for e in range(w_lo, w_hi + 1):
                        if e == e_old:
                            continue
                        val = get_regret(l_seg, e) + get_regret(e + 1, r_seg)
                        if val < best_pair:
                            best_pair = val
                            best_e = e
                    if best_e != e_old:
                        best_cv += best_pair - (get_regret(l_seg, e_old) + get_regret(e_old + 1, r_seg))
                        ends[p] = best_e
                        improved = True
                if not improved:
                    break
            if best_cv < R_UB:
                R_UB = best_cv

    # Strategy 1: Heuristic-Bounded Backward DP with Monotone-Regret Early Break & Suffix-Min Pruning
    # dp[s][l] = min regret to partition [l..N] into s segments (exact lex tie-break via ascending r)
    dp = [[INF] * (N + 2) for _ in range(K_lim + 1)]
    nxt = [[0] * (N + 2) for _ in range(K_lim + 1)]

    # Base layer s = 1: dp[1][l] = regret(l, N)
    # As l decreases from N down to 1, regret(l, N) is monotonically non-decreasing!
    dp1 = dp[1]
    nxt1 = nxt[1]
    dp1[1] = single_regret
    nxt1[1] = N
    # For l > 1, we only need dp[1][l] if it can be part of a solution with s >= 2,
    # which must beat exact_best_regret (currently single_regret) AND R_UB!
    lim1 = R_UB if R_UB < single_regret else single_regret - 1
    for l in range(N, 1, -1):
        hdr_pref = H_dht + (8 if pref_has_nz[l - 1] else 0)
        v = get_regret(l, N)
        if v + hdr_pref > lim1:
            break
        dp1[l] = v
        nxt1[l] = N

    best_regret = single_regret
    best_k = 1

    for s in range(2, K_lim + 1):
        limit = R_UB if R_UB < best_regret - 1 else best_regret - 1
        if limit < s * H_dht:
            break

        prev_dp = dp[s - 1]
        cur_dp = dp[s]
        cur_nxt = nxt[s]

        # Build active list of feasible next starts x = r + 1 and suffix minimum of prev_dp
        max_x = N - (s - 1) + 1
        min_suf = [INF] * (N + 3)
        ms = INF
        active_r = []
        # r ranges in [1 .. N - s + 1], x = r + 1 ranges in [2 .. N - s + 2]
        for x in range(max_x, 1, -1):
            vx = prev_dp[x]
            if vx < ms:
                ms = vx
            min_suf[x] = ms
        if ms == INF:
            break

        # Collect all r with prev_dp[r + 1] + H_dht <= limit (only these r can ever yield <= limit)
        r_thresh = limit - H_dht
        for r in range(1, max_x):
            if prev_dp[r + 1] <= r_thresh:
                active_r.append(r)
        if not active_r:
            break

        if s == K_lim:
            # Only l = 1 matters on the final layer
            l_range = (1,)
        else:
            l_range = range(1, max_x)

        import bisect

        for l in l_range:
            if l == 1:
                thresh = limit
            else:
                thresh = limit - H_dht - (8 if pref_has_nz[l - 1] else 0)
                if thresh < s * H_dht:
                    continue
            pos0 = bisect.bisect_left(active_r, l)
            if pos0 == len(active_r):
                continue
            best = thresh + 1
            br = 0
            for idx_r in range(pos0, len(active_r)):
                r = active_r[idx_r]
                ms_r = min_suf[r + 1]
                if ms_r >= best:
                    break
                pv = prev_dp[r + 1]
                if pv + H_dht >= best:
                    continue
                reg = get_regret(l, r)
                if reg + ms_r >= best:
                    break
                cand = reg + pv
                if cand < best:
                    best = cand
                    br = r
            if br:
                cur_dp[l] = best
                cur_nxt[l] = br

        if cur_dp[1] < best_regret:
            best_regret = cur_dp[1]
            best_k = s
            if best_regret < R_UB:
                R_UB = best_regret

    # Reconstruct optimal endpoints for (best_k, l=1)
    ends = []
    l = 1
    for rem in range(best_k, 0, -1):
        r = nxt[rem][l]
        ends.append(r)
        l = r + 1

    min_total_bits = best_regret + base_lb[N]
    sys.stdout.write(f"{min_total_bits} {best_k} {single_cost}\n{' '.join(map(str, ends))}\n")


if __name__ == "__main__":
    solve()
