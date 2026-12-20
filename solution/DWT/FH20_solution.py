import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    lam = int(data[1])
    max_d = int(data[2])
    vals = list(map(int, data[3 : 3 + n * n]))

    # Bottom-up level-by-level quadtree DP on flat block arrays!
    _abs = abs
    _sum = sum
    _map = map

    # Build levels 0..max_d storing only leaf_costs[d] (length 4^d)
    leaf_costs = [[_sum(_map(_abs, vals)) + lam]]
    blocks = [vals]
    m = n
    for d in range(1, max_d + 1):
        half = m >> 1
        step = m << 1
        end = m * m
        next_blocks = []
        costs = []
        nb_app = next_blocks.append
        c_app = costs.append
        need_blocks = d < max_d
        for blk in blocks:
            if need_blocks:
                ll = []
                lh = []
                hl = []
                hh = []
                la, lha, hla, hha = ll.append, lh.append, hl.append, hh.append
                s_ll = s_lh = s_hl = s_hh = 0
                for r in range(0, end, step):
                    r1 = r + m
                    for c in range(0, m, 2):
                        a = blk[r + c]
                        b = blk[r + c + 1]
                        u = blk[r1 + c]
                        v = blk[r1 + c + 1]
                        s0 = (a + b) >> 1
                        d0 = a - b
                        s1 = (u + v) >> 1
                        d1 = u - v
                        v_ll = (s0 + s1) >> 1
                        v_lh = (d0 + d1) >> 1
                        v_hl = s0 - s1
                        v_hh = d0 - d1
                        la(v_ll)
                        lha(v_lh)
                        hla(v_hl)
                        hha(v_hh)
                        s_ll += v_ll if v_ll >= 0 else -v_ll
                        s_lh += v_lh if v_lh >= 0 else -v_lh
                        s_hl += v_hl if v_hl >= 0 else -v_hl
                        s_hh += v_hh if v_hh >= 0 else -v_hh
                nb_app(ll)
                nb_app(lh)
                nb_app(hl)
                nb_app(hh)
                c_app(s_ll + lam)
                c_app(s_lh + lam)
                c_app(s_hl + lam)
                c_app(s_hh + lam)
            else:
                s_ll = s_lh = s_hl = s_hh = 0
                for r in range(0, end, step):
                    r1 = r + m
                    for c in range(0, m, 2):
                        a = blk[r + c]
                        b = blk[r + c + 1]
                        u = blk[r1 + c]
                        v = blk[r1 + c + 1]
                        s0 = (a + b) >> 1
                        d0 = a - b
                        s1 = (u + v) >> 1
                        d1 = u - v
                        v_ll = (s0 + s1) >> 1
                        v_lh = (d0 + d1) >> 1
                        v_hl = s0 - s1
                        v_hh = d0 - d1
                        s_ll += v_ll if v_ll >= 0 else -v_ll
                        s_lh += v_lh if v_lh >= 0 else -v_lh
                        s_hl += v_hl if v_hl >= 0 else -v_hl
                        s_hh += v_hh if v_hh >= 0 else -v_hh
                c_app(s_ll + lam)
                c_app(s_lh + lam)
                c_app(s_hl + lam)
                c_app(s_hh + lam)
        leaf_costs.append(costs)
        blocks = next_blocks
        m = half

    # Fold bottom-up: (cost, leaves, max_depth)
    cur_c = leaf_costs[max_d]
    cur_l = [1] * len(cur_c)
    cur_md = [max_d] * len(cur_c)
    for d in range(max_d - 1, -1, -1):
        lc = leaf_costs[d]
        cnt = len(lc)
        nc = [0] * cnt
        nl = [0] * cnt
        nmd = [0] * cnt
        for k in range(cnt):
            j = k << 2
            sc = cur_c[j] + cur_c[j + 1] + cur_c[j + 2] + cur_c[j + 3]
            if lc[k] <= sc:
                nc[k] = lc[k]
                nl[k] = 1
                nmd[k] = d
            else:
                nc[k] = sc
                nl[k] = cur_l[j] + cur_l[j + 1] + cur_l[j + 2] + cur_l[j + 3]
                md0 = cur_md[j]
                md1 = cur_md[j + 1]
                md2 = cur_md[j + 2]
                md3 = cur_md[j + 3]
                if md1 > md0:
                    md0 = md1
                if md2 > md0:
                    md0 = md2
                if md3 > md0:
                    md0 = md3
                nmd[k] = md0
        cur_c, cur_l, cur_md = nc, nl, nmd

    print(f"{cur_c[0]} {cur_l[0]} {cur_md[0]}")


if __name__ == "__main__":
    solve()
