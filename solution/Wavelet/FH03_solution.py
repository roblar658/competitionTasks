import sys
from itertools import repeat
from operator import add, rshift, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    lam = int(data[1])
    max_d = int(data[2])
    x = list(map(int, data[3 : 3 + n]))

    _abs = abs
    _sum = sum
    _map = map
    _add = add
    _sub = sub
    _rshift = rshift
    ones = repeat(1)
    two_lam = lam << 1

    def dp(v, m, depth):
        if m == 2:
            a, b = v[0], v[1]
            l1 = _abs(a) + _abs(b)
            leaf_cost = l1 + lam
            if depth == max_d or l1 <= lam:
                return leaf_cost, [depth]
            sc = _abs((a + b) >> 1) + _abs(a - b) + two_lam
            if sc < leaf_cost:
                return sc, [depth + 1, depth + 1]
            return leaf_cost, [depth]

        l1 = _sum(_map(_abs, v))
        leaf_cost = l1 + lam
        if depth == max_d or l1 <= lam:
            return leaf_cost, [depth]

        ev = v[0::2]
        od = v[1::2]
        if depth + 1 == max_d:
            sc = (
                _sum(_map(_abs, _map(_rshift, _map(_add, ev, od), ones)))
                + _sum(_map(_abs, _map(_sub, ev, od)))
                + two_lam
            )
            if sc < leaf_cost:
                return sc, [max_d, max_d]
            return leaf_cost, [depth]

        s = list(_map(_rshift, _map(_add, ev, od), ones))
        half = m >> 1
        lc, ld = dp(s, half, depth + 1)
        if lc + lam >= leaf_cost:
            return leaf_cost, [depth]

        d = list(_map(_sub, ev, od))
        rc, rd = dp(d, half, depth + 1)
        split_cost = lc + rc
        if leaf_cost <= split_cost:
            return leaf_cost, [depth]
        ld.extend(rd)
        return split_cost, ld

    cost, depths = dp(x, n, 0)
    sys.stdout.write(f"{cost} {len(depths)}\n{' '.join(map(str, depths))}\n")


if __name__ == "__main__":
    main()
