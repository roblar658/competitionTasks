import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    B = data[0]
    T = data[1]
    idx = 2

    raw_tables = []
    for t in range(T):
        mv = data[idx]
        lb = data[idx + 1]
        bc = data[idx + 2]
        uc = data[idx + 3]
        idx += 4
        cap = mv if lb == 0 else mv + (1 << lb) - 1
        raw_tables.append((mv, lb, bc, uc, cap, t))

    bands = []
    M_arr = [0] * B
    bmax = [0] * B
    gmax = 0
    for b in range(B):
        m = data[idx]
        idx += 1
        M_arr[b] = m
        end = idx + (m << 1)
        vals = data[idx:end]
        idx = end
        bands.append(vals)
        mx = max(vals) if vals else 0
        bmax[b] = mx
        if mx > gmax:
            gmax = mx

    INF = 1 << 60
    # Precompute 1D coordinate LUT per table, sum via C map(lut.__getitem__, vals)
    cost_mat = []
    caps = []
    lut_len = gmax + 1
    for mv, lb, bc, uc, cap, t in raw_tables:
        caps.append(cap)
        if mv < lut_len:
            lut = [0] * lut_len
            for v in range(1, mv + 1):
                lut[v] = uc * v + 1
            esc_v = uc * mv + lb + 1
            for v in range(mv + 1, lut_len):
                lut[v] = esc_v
        else:
            lut = [0] * lut_len
            for v in range(1, lut_len):
                lut[v] = uc * v + 1
        get = lut.__getitem__
        row = [0] * (B + 1)
        acc = 0
        for b in range(B):
            if bmax[b] <= cap:
                acc += bc * M_arr[b] + sum(map(get, bands[b]))
            row[b + 1] = acc
        cost_mat.append(row)

    # Best region 0: [0, r0)
    best0_c = [INF] * B
    best0_t = [-1] * B
    pmax = 0
    for r0 in range(1, B - 1):
        if bmax[r0 - 1] > pmax:
            pmax = bmax[r0 - 1]
        bc = INF
        bt = -1
        for t in range(T):
            if caps[t] >= pmax:
                c = cost_mat[t][r0]
                if c < bc:
                    bc = c
                    bt = t
        best0_c[r0] = bc
        best0_t[r0] = bt

    # Best region 2: [r1, B)
    best2_c = [INF] * B
    best2_t = [-1] * B
    smax = 0
    for r1 in range(B - 1, 1, -1):
        if bmax[r1] > smax:
            smax = bmax[r1]
        bc = INF
        bt = -1
        for t in range(T):
            if caps[t] >= smax:
                row = cost_mat[t]
                c = row[B] - row[r1]
                if c < bc:
                    bc = c
                    bt = t
        best2_c[r1] = bc
        best2_t[r1] = bt

    # 3-stage DP: compute best (cost, r0, t0, t1) ending at each r1
    best_ans = None
    best_cost = INF
    for r1 in range(2, B):
        c2 = best2_c[r1]
        if c2 >= INF:
            continue
        t2 = best2_t[r1]
        seg_max = 0
        for r0 in range(r1 - 1, 0, -1):
            v = bmax[r0]
            if v > seg_max:
                seg_max = v
            c0 = best0_c[r0]
            if c0 >= INF:
                continue
            base = c0 + c2
            if base > best_cost:
                continue
            b1c = INF
            b1t = -1
            for t in range(T):
                if caps[t] >= seg_max:
                    row = cost_mat[t]
                    c1 = row[r1] - row[r0]
                    if c1 < b1c:
                        b1c = c1
                        b1t = t
            if b1c < INF:
                tot = base + b1c
                cand = (r0, r1, best0_t[r0], b1t, t2)
                if tot < best_cost or (tot == best_cost and cand < best_ans):
                    best_cost = tot
                    best_ans = cand

    if best_ans is None:
        sys.stdout.write("-1\n")
    else:
        r0, r1, t0, t1, t2 = best_ans
        sys.stdout.write(f"{best_cost} {r0} {r1} {t0} {t1} {t2}\n")


if __name__ == "__main__":
    solve()
