import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    M = int(raw[0])
    K_max = int(raw[1])
    H_scan = int(raw[2])

    # Precompute EOBn cost table for run length L in 0..M (M <= 2000 < 16383)
    EOBN = [0] * (M + 1)
    for L in range(1, M + 1):
        EOBN[L] = 3 + L.bit_length()

    # Precompute gap_cost(g) = (g // 16) * 11 + (g % 16) // 4
    gap_cost = [((g >> 4) * 11) + ((g & 15) >> 2) for g in range(63)]
    bl_cost = [0] * 1024
    for v in range(1, 1024):
        bl_cost[v] = 3 + (v.bit_length() << 1)

    # Part 1 statistics: O(nnz) extraction
    pair_cnt = [[0] * 64 for _ in range(64)]
    amp_pos = [0] * 64
    nz_at_pos = [0] * 64

    # Per-block nonzero position lists for Part 2 incremental reverse sweep
    nz_lists = [None] * M
    zero_b = b"0"
    idx = 3
    for b in range(M):
        prev = 0
        lst = []
        for pos in range(1, 64):
            tok = raw[idx]
            idx += 1
            if tok != zero_b:
                v = int(tok)
                if v:
                    if v < 0:
                        v = -v
                    amp_pos[pos] += bl_cost[v]
                    nz_at_pos[pos] += 1
                    pair_cnt[prev][pos] += 1
                    prev = pos
                    lst.append(pos)
        nz_lists[b] = lst

    # O(63^2) prefix sums for Part 1 (exact active-block bits + single-block EOBs + H_scan)
    amp_pref = [0] * 64
    for p in range(1, 64):
        amp_pref[p] = amp_pref[p - 1] + amp_pos[p]

    # col_pref[l][pos] = sum_{a=0..l-1} pair_cnt[a][pos]
    col_pref = [[0] * 64 for _ in range(64)]
    for pos in range(1, 64):
        s = 0
        for l in range(1, pos + 1):
            s += pair_cnt[l - 1][pos]
            col_pref[l][pos] = s

    # inter_col[l][b] = sum_{a=l..b-1} pair_cnt[a][b] * gap_cost[b - a - 1]
    inter_col = [[0] * 64 for _ in range(64)]
    for b_pos in range(2, 64):
        s = 0
        for l in range(b_pos - 1, 0, -1):
            c = pair_cnt[l][b_pos]
            if c:
                s += c * gap_cost[b_pos - l - 1]
            inter_col[l][b_pos] = s

    # cost[l][r] initialized with Part 1
    cost = [[0] * 64 for _ in range(64)]
    for l in range(1, 64):
        cpl = col_pref[l]
        icl = inter_col[l]
        cl = cost[l]
        amp_l = amp_pref[l - 1]
        act = 0
        lead = 0
        inter = 0
        for r in range(l, 64):
            cp = cpl[r]
            act += cp
            if cp:
                lead += cp * gap_cost[r - l]
            inter += icl[r]
            cl[r] = H_scan + (amp_pref[r] - amp_l) + lead + inter + ((act - nz_at_pos[r]) << 2)

    # Strategy 1 (Part 2): O(63 * M) Incremental Reverse-Sweep Interval-Merging
    # Maintain persistent base_rl for blocks already all-zero on [l..63], and buckets[first_nz]
    ptr = [0] * M
    buckets = [[] for _ in range(64)]
    base_rl = [0] * (M + 2)
    base_eobn = 0

    for b in range(M):
        lst = nz_lists[b]
        if lst:
            buckets[lst[0]].append(b + 1)  # 1-indexed block id
        else:
            b1 = b + 1
            left = base_rl[b1 - 1]
            right = base_rl[b1 + 1]
            nl = left + right + 1
            base_eobn += EOBN[nl] - EOBN[left] - EOBN[right]
            base_rl[b1 - left] = nl
            base_rl[b1 + right] = nl

    for l in range(1, 64):
        cl = cost[l]
        cl[63] += base_eobn
        if l < 63:
            rl = base_rl[:]
            eobn = base_eobn
            for r in range(63, l, -1):
                bkt = buckets[r]
                if bkt:
                    for b1 in bkt:
                        left = rl[b1 - 1]
                        right = rl[b1 + 1]
                        nl = left + right + 1
                        eobn += EOBN[nl] - EOBN[left] - EOBN[right]
                        rl[b1 - left] = nl
                        rl[b1 + right] = nl
                cl[r - 1] += eobn

        # Advance blocks whose first_nz was l
        bkt_l = buckets[l]
        if bkt_l:
            for b1 in bkt_l:
                b = b1 - 1
                p_next = ptr[b] + 1
                ptr[b] = p_next
                lst = nz_lists[b]
                if p_next < len(lst):
                    buckets[lst[p_next]].append(b1)
                else:
                    left = base_rl[b1 - 1]
                    right = base_rl[b1 + 1]
                    nl = left + right + 1
                    base_eobn += EOBN[nl] - EOBN[left] - EOBN[right]
                    base_rl[b1 - left] = nl
                    base_rl[b1 + right] = nl
            bkt_l.clear()

    single_scan_bits = cost[1][63]
    K_lim = K_max if K_max < 63 else 63

    # Backward DP for exact (min_bits, min_k, lex_min endpoints)
    INF = 1 << 60
    dp = [[INF] * 65 for _ in range(K_lim + 1)]
    nxt = [[0] * 65 for _ in range(K_lim + 1)]
    for l in range(1, 64):
        dp[1][l] = cost[l][63]
        nxt[1][l] = 63

    best_bits = single_scan_bits
    best_k = 1

    for s in range(2, K_lim + 1):
        prev_dp = dp[s - 1]
        cur_dp = dp[s]
        cur_nxt = nxt[s]
        l_range = (1,) if s == K_lim else range(1, 65 - s)
        max_r = 64 - s
        for l in l_range:
            cl = cost[l]
            best = INF
            br = 0
            for r in range(l, max_r + 1):
                v = cl[r] + prev_dp[r + 1]
                if v < best:
                    best = v
                    br = r
            cur_dp[l] = best
            cur_nxt[l] = br
        if cur_dp[1] < best_bits:
            best_bits = cur_dp[1]
            best_k = s

    ends = []
    l = 1
    for rem in range(best_k, 0, -1):
        r = nxt[rem][l]
        ends.append(r)
        l = r + 1

    sys.stdout.write(f"{best_bits} {best_k} {single_scan_bits}\n{' '.join(map(str, ends))}\n")


if __name__ == "__main__":
    solve()
