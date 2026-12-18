import sys


def solve():
    data = sys.stdin.read().split()
    if not data:
        return

    n = int(data[0])
    lam = int(data[1])
    max_d = int(data[2])
    matrix = list(map(int, data[3 : 3 + n * n]))

    three_lam = lam * 3
    four_lam = lam * 4
    _abs = abs
    _sum = sum
    _map = map
    _zip = zip

    def dp(block, m, depth):
        # Hurtigvei for 2x2-blokker: unngår lister og rekursjon ned til 1x1
        if m == 2:
            a, b, u, v = block
            l1 = _abs(a) + _abs(b) + _abs(u) + _abs(v)
            leaf_cost = l1 + lam
            if depth == max_d or l1 <= three_lam:
                return leaf_cost, 1, depth

            s0 = (a + b) >> 1
            d0 = a - b
            s1 = (u + v) >> 1
            d1 = u - v
            split_cost = (
                _abs((s0 + s1) >> 1)
                + _abs((d0 + d1) >> 1)
                + _abs(s0 - s1)
                + _abs(d0 - d1)
                + four_lam
            )
            if split_cost < leaf_cost:
                return split_cost, 4, depth + 1
            return leaf_cost, 1, depth

        l1 = _sum(_map(_abs, block))
        leaf_cost = l1 + lam
        if depth == max_d or l1 <= three_lam:
            return leaf_cost, 1, depth

        step = m << 1
        end = m * m

        # Siste mulige splittenivå: barna kan ikke splittes videre, så vi unngår 4 nye lister
        if depth + 1 == max_d:
            limit = l1 - three_lam
            split_norm = 0
            for r in range(0, end, step):
                r1 = r + m
                r2 = r + step
                for a, b, u, v in _zip(
                    block[r:r1:2],
                    block[r + 1 : r1 : 2],
                    block[r1:r2:2],
                    block[r1 + 1 : r2 : 2],
                ):
                    s0 = (a + b) >> 1
                    d0 = a - b
                    s1 = (u + v) >> 1
                    d1 = u - v
                    split_norm += (
                        _abs((s0 + s1) >> 1)
                        + _abs((d0 + d1) >> 1)
                        + _abs(s0 - s1)
                        + _abs(d0 - d1)
                    )
                if split_norm >= limit:
                    return leaf_cost, 1, depth
            return split_norm + four_lam, 4, max_d

        # Sammenslått 2D S-transform i ett gjennomløp (flate 1D-lister)
        ll = []
        lh = []
        hl = []
        hh = []
        ll_a = ll.append
        lh_a = lh.append
        hl_a = hl.append
        hh_a = hh.append

        for r in range(0, end, step):
            r1 = r + m
            r2 = r + step
            for a, b, u, v in _zip(
                block[r:r1:2],
                block[r + 1 : r1 : 2],
                block[r1:r2:2],
                block[r1 + 1 : r2 : 2],
            ):
                s0 = (a + b) >> 1
                d0 = a - b
                s1 = (u + v) >> 1
                d1 = u - v
                ll_a((s0 + s1) >> 1)
                lh_a((d0 + d1) >> 1)
                hl_a(s0 - s1)
                hh_a(d0 - d1)

        half = m >> 1
        next_d = depth + 1
        split_cost = 0
        split_leaves = 0
        split_max_d = depth
        rem_lam = three_lam

        for child in (ll, lh, hl, hh):
            c_cost, c_leaves, c_d = dp(child, half, next_d)
            split_cost += c_cost
            if split_cost + rem_lam >= leaf_cost:
                return leaf_cost, 1, depth
            rem_lam -= lam
            split_leaves += c_leaves
            if c_d > split_max_d:
                split_max_d = c_d

        return split_cost, split_leaves, split_max_d

    min_cost, leaf_count, max_leaf_depth = dp(matrix, n, 0)
    print(f"{min_cost} {leaf_count} {max_leaf_depth}")


if __name__ == "__main__":
    solve()
