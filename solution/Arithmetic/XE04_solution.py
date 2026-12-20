import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    k = int(raw[0])
    m = int(raw[1])
    f = list(map(int, raw[2:2 + k]))
    s = sum(f)

    q = [0] * k
    rem = [0] * k
    cur = 0
    for i in range(k):
        qv, rv = divmod(f[i] * m, s)
        if qv == 0:
            qv = 1
        q[i] = qv
        rem[i] = rv
        cur += qv

    if cur < m:
        deficit = m - cur
        # Integer-packed sort key: (-rem, -f, i)
        keys = [((-rem[i] * 1000001 - f[i]) << 9) | i for i in range(k)]
        keys.sort()
        for v in keys[:deficit]:
            q[v & 511] += 1
    elif cur > m:
        # Exact O(K log M) water-filling reduction
        excess = cur - m
        lo = 1
        hi = max(q)
        while lo < hi:
            mid = (lo + hi) >> 1
            removed = 0
            for qi in q:
                if qi > mid:
                    removed += qi - mid
            if removed <= excess:
                hi = mid
            else:
                lo = mid + 1
        # All items with q[i] > lo are reduced to lo; remaining `left` items at >= lo are reduced by 1 more to lo - 1
        # Wait: ensure `lo >= 1`: at mid = lo, removed <= excess; if removed == excess, done!
        # Otherwise removed < excess and at lo - 1, removed_prev > excess, so lo >= 2!
        left = excess
        cands = []
        for i, qi in enumerate(q):
            if qi > lo:
                left -= qi - lo
                q[i] = lo
                cands.append((rem[i], -i))
            elif qi == lo:
                cands.append((rem[i], -i))
        if left > 0:
            cands.sort()
            for _, neg_i in cands[:left]:
                q[-neg_i] -= 1

    sys.stdout.write(" ".join(map(str, q)) + "\n")


if __name__ == "__main__":
    solve()
