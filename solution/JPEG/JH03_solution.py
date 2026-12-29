import sys
from functools import cmp_to_key
from itertools import repeat
from operator import add


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    M = data[0]
    P = data[1]
    B = data[2]
    q_cand = data[3 : 3 + P]
    w = data[3 + P : 67 + P]
    off = 67 + P

    cols_nz = [None] * 64
    max_a = 0
    for k in range(64):
        nz = [x if x > 0 else -x for x in data[off + k :: 64] if x]
        cols_nz[k] = nz
        if nz:
            mx = max(nz)
            if mx > max_a:
                max_a = mx

    bl = [0] * (max_a + 1)
    for v in range(1, max_a + 1):
        bl[v] = 2 + (v.bit_length() << 1)
    bl[0] = 1

    err_tbls = [None] * P
    bit_tbls = [None] * P
    for p in range(P):
        q = q_cand[p]
        qh = q >> 1
        et = [0] * (max_a + 1)
        bt = [1] * (max_a + 1)
        for a in range(1, max_a + 1):
            v = (a + qh) // q
            d = a - v * q
            et[a] = d * d
            bt[a] = bl[v]
        err_tbls[p] = et
        bit_tbls[p] = bt

    base_R = 0
    base_D = 0
    groups = []

    for k in range(64):
        nz = cols_nz[k]
        if not nz:
            base_R += M
            continue
        n_zero = M - len(nz)
        wk = w[k]
        opts = []
        for p in range(P):
            r = n_zero + sum(map(bit_tbls[p].__getitem__, nz))
            d = wk * sum(map(err_tbls[p].__getitem__, nz))
            opts.append((r, d))
        opts.sort()
        r0, d0 = opts[0]
        base_R += r0
        base_D += d0
        last_d = d0
        pareto = []
        for r, d in opts[1:]:
            if d < last_d:
                pareto.append((r - r0, d0 - d))
                last_d = d
        if pareto:
            groups.append(pareto)

    B_rem = B - base_R
    if B_rem < 0:
        sys.stdout.write("-1 -1\n")
        return

    active = []
    max_sum_dr = 0
    max_sum_g = 0
    for pareto in groups:
        filt = [opt for opt in pareto if opt[0] <= B_rem]
        if filt:
            active.append(filt)
            max_sum_dr += filt[-1][0]
            max_sum_g += filt[-1][1]

    if max_sum_dr <= B_rem:
        sys.stdout.write(f"{base_D - max_sum_g} {base_R + max_sum_dr}\n")
        return

    # Strategy 3: Exact Integer Lagrangian Relaxation (Dyer-Zemel Upper Hull)
    # + Reduced-Cost Variable Fixing + Rate-Windowed Exact DP
    G = len(active)
    full_groups = [[(0, 0)] + opts for opts in active]

    # Build upper concave hull per group & collect incremental segments
    segs = []
    for gi in range(G):
        hull = [(0, 0)]
        for r, g in active[gi]:
            while len(hull) >= 2:
                r1, g1 = hull[-2]
                r2, g2 = hull[-1]
                if (g - g2) * (r2 - r1) >= (g2 - g1) * (r - r2):
                    hull.pop()
                else:
                    break
            hull.append((r, g))
        for j in range(1, len(hull)):
            dr = hull[j][0] - hull[j - 1][0]
            dg = hull[j][1] - hull[j - 1][1]
            segs.append((dg, dr, gi, hull[j][0], hull[j][1]))

    # Exact descending slope sort: dg1/dr1 > dg2/dr2 <=> dg1*dr2 > dg2*dr1
    def cmp_seg(a: tuple, b: tuple) -> int:
        lhs = a[0] * b[1]
        rhs = b[0] * a[1]
        if lhs > rhs:
            return -1
        if lhs < rhs:
            return 1
        return a[1] - b[1]

    segs.sort(key=cmp_to_key(cmp_seg))

    # Solve exact LP relaxation to find critical rational slope p/q and initial integer solution
    cur_r = 0
    cur_g = 0
    grp_r = [0] * G
    grp_g = [0] * G
    p_crit = 0
    q_crit = 1
    break_idx = len(segs)

    for idx_s, (dg, dr, gi, nr, ng) in enumerate(segs):
        if cur_r + dr <= B_rem:
            cur_r += dr
            cur_g += dg
            grp_r[gi] = nr
            grp_g[gi] = ng
        else:
            p_crit = dg
            q_crit = dr
            break_idx = idx_s
            break

    # Tighten integer lower bound LB by greedy packing of remaining non-hull/hull upgrades
    # and 1-item local swaps
    rem_b = B_rem - cur_r
    if rem_b > 0:
        # Try upgrading individual groups greedily by best gain/delta_r among options that fit
        while rem_b > 0:
            best_gi = -1
            best_opt = None
            best_dg = 0
            best_dr = 1
            for gi in range(G):
                cr = grp_r[gi]
                cg = grp_g[gi]
                for r, g in full_groups[gi]:
                    dr = r - cr
                    if 0 < dr <= rem_b and g > cg:
                        dg = g - cg
                        if best_gi == -1 or dg * best_dr > best_dg * dr:
                            best_gi = gi
                            best_opt = (r, g)
                            best_dg = dg
                            best_dr = dr
            if best_gi == -1:
                break
            grp_r[best_gi], grp_g[best_gi] = best_opt
            cur_r += best_dr
            cur_g += best_dg
            rem_b -= best_dr

    LB = cur_g

    # Exact integer Lagrangian reduced-cost pruning using rational multiplier p_crit / q_crit:
    # For every feasible solution x with G(x) >= LB:
    #   q*G(x) = Z_q - p*(B_rem - R(x)) - sum_k pen_q(k, x_k)
    #   => sum_k pen_q(k, x_k) + p*(B_rem - R(x)) <= Z_q - q*LB = GAP_q
    Z_q = p_crit * B_rem
    M_vals = [0] * G
    lag_lists = [None] * G
    for gi in range(G):
        lv = [q_crit * g - p_crit * r for r, g in full_groups[gi]]
        mv = max(lv)
        M_vals[gi] = mv
        lag_lists[gi] = lv
        Z_q += mv

    GAP_q = Z_q - q_crit * LB

    # Eliminate dominated options with pen_q > GAP_q and fix singleton groups
    fixed_r = 0
    fixed_g = 0
    rem_groups = []
    for gi in range(G):
        mv = M_vals[gi]
        lv = lag_lists[gi]
        fg = full_groups[gi]
        surv = [fg[i] for i in range(len(fg)) if mv - lv[i] <= GAP_q]
        if len(surv) == 1:
            fixed_r += surv[0][0]
            fixed_g += surv[0][1]
        else:
            r0, g0 = surv[0]
            fixed_r += r0
            fixed_g += g0
            rem_groups.append([(r - r0, g - g0) for r, g in surv[1:]])

    B_sub = B_rem - fixed_r
    if not rem_groups:
        sys.stdout.write(f"{base_D - fixed_g} {base_R + fixed_r}\n")
        return

    # Filter options > B_sub
    final_groups = []
    max_sub_dr = 0
    max_sub_g = 0
    for opts in rem_groups:
        filt = [opt for opt in opts if opt[0] <= B_sub]
        if filt:
            final_groups.append(filt)
            max_sub_dr += filt[-1][0]
            max_sub_g += filt[-1][1]

    if max_sub_dr <= B_sub:
        sys.stdout.write(f"{base_D - fixed_g - max_sub_g} {base_R + fixed_r + max_sub_dr}\n")
        return

    # Rate-windowed exact DP on the small set of unfixed groups
    # Exact lower bound on total extra rate: R >= B_rem - GAP_q // p_crit
    R_lo_sub = B_rem - (GAP_q // p_crit) - fixed_r
    if R_lo_sub < 0:
        R_lo_sub = 0

    final_groups.sort(key=lambda g: g[-1][0])
    dp = [0]
    cur_cap = 0

    for opts in final_groups:
        new_cap = cur_cap + opts[-1][0]
        if new_cap > B_sub:
            new_cap = B_sub
        if new_cap > cur_cap:
            dp.extend([dp[cur_cap]] * (new_cap - cur_cap))
        ndp = dp[:]
        end = new_cap + 1
        for dr, gain in opts:
            ndp[dr:end] = map(max, ndp[dr:end], map(add, dp[: end - dr], repeat(gain)))
        dp = ndp
        cur_cap = new_cap

    best_sub_g = dp[cur_cap]
    # Find smallest r in [R_lo_sub .. cur_cap] achieving best_sub_g
    start_idx = R_lo_sub if R_lo_sub <= cur_cap else 0
    best_sub_r = dp.index(best_sub_g, start_idx)

    sys.stdout.write(f"{base_D - fixed_g - best_sub_g} {base_R + fixed_r + best_sub_r}\n")


if __name__ == "__main__":
    solve()
