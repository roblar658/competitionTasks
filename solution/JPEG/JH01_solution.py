import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    K = data[0]
    lam = data[1]
    eob_bits = data[2]
    zrl_bits = data[3]
    q = [0] + data[4:67]

    idx = 67
    H = [None] * 16
    for r in range(16):
        H[r] = [0] + data[idx : idx + 10]
        idx += 10

    bl = [0] * 1024
    for v in range(1, 1024):
        bl[v] = v.bit_length()

    # Precompute G_bits[gap][s] and G_key[gap][s] = ((lam * bits) << 12) + bits
    G_bits = [[0] * 11 for _ in range(63)]
    G_key = [[0] * 11 for _ in range(63)]
    for gap in range(63):
        z_cost = (gap >> 4) * zrl_bits
        hr = H[gap & 15]
        gb = G_bits[gap]
        gk = G_key[gap]
        for s in range(1, 11):
            b = z_cost + hr[s] + s
            gb[s] = b
            gk[s] = ((lam * b) << 12) + b

    # Transpose G_key by s for faster indexed access: Gs[s][gap]
    Gs = [[G_key[g][s] for g in range(63)] for s in range(11)]

    eob_key = ((lam * eob_bits) << 12) + eob_bits
    q_half = [qv >> 1 for qv in q]

    sum_J = 0
    sum_D = 0
    sum_R = 0
    naive_sum_J = 0
    first_v = None

    for blk in range(K):
        c = data[idx : idx + 63]
        idx += 63

        zero_D = 0
        naive_D = 0
        naive_R = 0
        prev_n = 0

        # Collect nonzero positions and pruned (t, s, delta_d_shifted) candidates
        nz_pos = []
        nz_cands = []
        nz_sgn = []

        for i in range(1, 64):
            ci = c[i - 1]
            if ci == 0:
                continue
            if ci > 0:
                a = ci
                sgn = 1
            else:
                a = -ci
                sgn = -1
            a2 = a * a
            zero_D += a2
            qi = q[i]

            # Naive rounding
            vn = (a + q_half[i]) // qi
            if vn == 0:
                naive_D += a2
            else:
                dn = a - vn * qi
                naive_D += dn * dn
                naive_R += G_bits[i - prev_n - 1][bl[vn]]
                prev_n = i

            base = a // qi
            if base > 1023:
                base = 1023
            ceil_v = (a + qi - 1) // qi
            if ceil_v > 1023:
                ceil_v = 1023
            lo = base - 1 if base > 1 else 1

            # At most 3 candidates -> at most 2 distinct bit_lengths
            s0 = bl[lo]
            d0 = a - lo * qi
            dd0 = d0 * d0 - a2
            t0 = lo

            if ceil_v == lo:
                cands = ((t0, s0, dd0 << 12),)
            else:
                t1 = lo + 1
                s1 = bl[t1]
                d1 = a - t1 * qi
                dd1 = d1 * d1 - a2
                if ceil_v == t1:
                    if s1 == s0:
                        if dd1 < dd0:
                            cands = ((t1, s1, dd1 << 12),)
                        else:
                            cands = ((t0, s0, dd0 << 12),)
                    else:
                        cands = ((t0, s0, dd0 << 12), (t1, s1, dd1 << 12))
                else:
                    t2 = ceil_v
                    s2 = bl[t2]
                    d2 = a - t2 * qi
                    dd2 = d2 * d2 - a2
                    if s1 == s0:
                        if dd1 < dd0:
                            t0, dd0 = t1, dd1
                        if s2 == s0:
                            if dd2 < dd0:
                                t0, dd0 = t2, dd2
                            cands = ((t0, s0, dd0 << 12),)
                        else:
                            cands = ((t0, s0, dd0 << 12), (t2, s2, dd2 << 12))
                    else:
                        # s0 < s1, and s2 must equal s1
                        if dd2 < dd1:
                            t1, dd1 = t2, dd2
                        cands = ((t0, s0, dd0 << 12), (t1, s1, dd1 << 12))

            nz_pos.append(i)
            nz_cands.append(cands)
            nz_sgn.append(sgn)

        if prev_n < 63:
            naive_R += eob_bits
        naive_sum_J += naive_D + lam * naive_R

        m = len(nz_pos)
        if m == 0:
            sum_J += lam * eob_bits
            sum_R += eob_bits
            if blk == 0:
                first_v = [0] * 63
            continue

        # Strategy 1: Sparse Backward Viterbi DP over nonzero positions only
        # States: 0..m where state u (1..m) is position nz_pos[u-1], state 0 is pos 0
        # Pre-packed cand lists for flat backward iteration
        # Process u from m down to 0
        if blk == 0:
            dp = [0] * (m + 1)
            nxt_u = [0] * (m + 1)
            nxt_t = [0] * (m + 1)
            # Store evaluated candidate entries in reverse j order for exact lex tie-break
            # Entry: (pos_j, s, base_key, u_j, t)
            eval_cands = []
            for u in range(m, 0, -1):
                pos_i = nz_pos[u - 1]
                best = 0 if pos_i == 63 else eob_key
                bu = 0
                bt = 0
                for pos_j, g_s, bkey, uj, tj in eval_cands:
                    val = bkey + g_s[pos_j - pos_i - 1]
                    if val < best:
                        best = val
                        bu = uj
                        bt = tj
                dp[u] = best
                nxt_u[u] = bu
                nxt_t[u] = bt
                for t_c, s_c, dd_sh in nz_cands[u - 1]:
                    eval_cands.append((pos_i, Gs[s_c], dd_sh + best, u, t_c))

            best = eob_key
            bu = 0
            bt = 0
            for pos_j, g_s, bkey, uj, tj in eval_cands:
                val = bkey + g_s[pos_j - 1]
                if val < best:
                    best = val
                    bu = uj
                    bt = tj
            dp[0] = best
            nxt_u[0] = bu
            nxt_t[0] = bt

            v_out = [0] * 63
            cur = nxt_u[0]
            ct = nxt_t[0]
            while cur:
                p = nz_pos[cur - 1]
                v_out[p - 1] = nz_sgn[cur - 1] * ct
                ct = nxt_t[cur]
                cur = nxt_u[cur]
            first_v = v_out
        else:
            # Blocks 2..K: only need best_key at pos 0, no parent arrays
            eval_cands = []
            for u in range(m - 1, -1, -1):
                pos_i = nz_pos[u]
                best = 0 if pos_i == 63 else eob_key
                for pos_j, g_s, bkey in eval_cands:
                    val = bkey + g_s[pos_j - pos_i - 1]
                    if val < best:
                        best = val
                for _, s_c, dd_sh in nz_cands[u]:
                    eval_cands.append((pos_i, Gs[s_c], dd_sh + best))
            best = eob_key
            for pos_j, g_s, bkey in eval_cands:
                val = bkey + g_s[pos_j - 1]
                if val < best:
                    best = val

        best_R = best & 4095
        best_J = zero_D + (best >> 12)
        sum_J += best_J
        sum_D += best_J - lam * best_R
        sum_R += best_R

    out = [f"{sum_J} {sum_D} {sum_R} {naive_sum_J}", " ".join(map(str, first_v))]
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
