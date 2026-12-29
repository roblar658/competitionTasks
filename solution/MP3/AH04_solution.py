import sys
from itertools import repeat
from operator import add


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    T = data[0]
    S = data[1]
    R_max = data[2]
    R_0 = data[3]
    idx = 4

    orig_choices = [None] * T
    fwd_choices = [None] * T
    for t in range(T):
        k = data[idx]
        idx += 1
        ch = []
        by_cost = {}
        for _ in range(k):
            c = data[idx]
            d = data[idx + 1]
            idx += 2
            ch.append((c, d))
            prev_d = by_cost.get(c)
            if prev_d is None or d < prev_d:
                by_cost[c] = d
        orig_choices[t] = ch
        # Keep only choices not STRICTLY dominated in distortion by a cheaper-or-equal cost
        # (equal dist with larger cost is kept so tight-edge DAG stays 100% exact!)
        items = sorted(by_cost.items())  # sorted by cost ascending
        kept = []
        min_d = 1 << 60
        for c, d in items:
            if d <= min_d:
                if d < min_d:
                    min_d = d
                kept.append((c, d))
        fwd_choices[t] = kept

    INF = 1 << 60
    full_inf = [INF] * (R_max + 1)
    fdist = [None] * (T + 1)
    cur = full_inf[:]
    cur[R_0] = 0
    fdist[0] = cur
    lo = R_0
    hi = R_0

    # Phase 1: Forward slice-vectorized DP computing exact fdist[t][r] (no bit packing!)
    for t in range(T):
        nxt = full_inf[:]
        new_lo = R_max + 1
        new_hi = -1
        for c, d in fwd_choices[t]:
            r_start = c - S
            if r_start < lo:
                r_start = lo
            if r_start > hi:
                continue
            shift = S - c
            r_cap = R_max - shift
            if r_cap > hi:
                dst_lo = r_start + shift
                dst_hi = hi + shift + 1
                nxt[dst_lo:dst_hi] = map(
                    min, nxt[dst_lo:dst_hi], map(add, cur[r_start : hi + 1], repeat(d))
                )
                if dst_lo < new_lo:
                    new_lo = dst_lo
                if dst_hi - 1 > new_hi:
                    new_hi = dst_hi - 1
            elif r_cap <= r_start:
                mv = min(cur[r_start : hi + 1]) + d
                if mv < nxt[R_max]:
                    nxt[R_max] = mv
                if R_max < new_lo:
                    new_lo = R_max
                new_hi = R_max
            else:
                dst_lo = r_start + shift
                nxt[dst_lo:R_max] = map(
                    min, nxt[dst_lo:R_max], map(add, cur[r_start:r_cap], repeat(d))
                )
                mv = min(cur[r_cap : hi + 1]) + d
                if mv < nxt[R_max]:
                    nxt[R_max] = mv
                if dst_lo < new_lo:
                    new_lo = dst_lo
                new_hi = R_max
        if new_hi < 0:
            sys.stdout.write("-1 -1\n")
            return
        cur = nxt
        fdist[t + 1] = cur
        lo = new_lo
        hi = new_hi

    opt_dist = INF
    final_res = -1
    for r in range(R_max, -1, -1):
        v = cur[r]
        if v < opt_dist:
            opt_dist = v
            final_res = r
    if opt_dist >= INF:
        sys.stdout.write("-1 -1\n")
        return

    # Phase 2: Backward tight-edge shortest-path DAG reachability from (T, final_res)
    good = [None] * (T + 1)
    good[T] = {final_res}
    for t in range(T - 1, -1, -1):
        g_next = good[t + 1]
        fd_t = fdist[t]
        fd_n = fdist[t + 1]
        g_cur = set()
        for c, d in fwd_choices[t]:
            shift = S - c
            for rn in g_next:
                target_d = fd_n[rn] - d
                if rn < R_max:
                    r = rn - shift
                    if 0 <= r <= R_max and fd_t[r] == target_d:
                        g_cur.add(r)
                else:
                    r_lo = R_max - shift
                    if r_lo < 0:
                        r_lo = 0
                    if r_lo < c - S:
                        r_lo = c - S
                    for r in range(r_lo, R_max + 1):
                        if fd_t[r] == target_d:
                            g_cur.add(r)
        good[t] = g_cur

    # Phase 3: Forward greedy lexicographically smallest path along tight edges in good
    seq = [0] * T
    r = R_0
    for t in range(T):
        fd_tr = fdist[t][r]
        fd_n = fdist[t + 1]
        g_n = good[t + 1]
        r_plus_s = r + S
        for j, (c, d) in enumerate(orig_choices[t]):
            if c <= r_plus_s:
                rn = r_plus_s - c
                if rn > R_max:
                    rn = R_max
                if rn in g_n and fd_tr + d == fd_n[rn]:
                    seq[t] = j
                    r = rn
                    break

    sys.stdout.write(f"{opt_dist} {final_res}\n")
    sys.stdout.write(" ".join(map(str, seq)) + "\n")


if __name__ == "__main__":
    solve()
