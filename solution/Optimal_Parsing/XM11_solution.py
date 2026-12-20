import sys

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    k = int(data[1])
    if k >= n - 1:
        sys.stdout.write("1\n")
        return

    a = list(map(int, data[2:2 + n]))
    # Compress consecutive identical runs + remap values to 0..U-1
    r_val = []
    r_cnt = []
    val_map = {}
    tot_by_val = []
    prev = a[0]
    cnt = 1
    for v in a[1:]:
        if v == prev:
            cnt += 1
        else:
            uid = val_map.get(prev)
            if uid is None:
                uid = len(tot_by_val)
                val_map[prev] = uid
                tot_by_val.append(0)
            r_val.append(uid)
            r_cnt.append(cnt)
            tot_by_val[uid] += cnt
            prev = v
            cnt = 1
    uid = val_map.get(prev)
    if uid is None:
        uid = len(tot_by_val)
        val_map[prev] = uid
        tot_by_val.append(0)
    r_val.append(uid)
    r_cnt.append(cnt)
    tot_by_val[uid] += cnt

    m = len(r_val)
    if k == 0 or m == 1:
        sys.stdout.write(f"{m}\n")
        return
    need = n - k
    if max(tot_by_val) >= need:
        sys.stdout.write("1\n")
        return

    # Outer loop over compressed runs, inner reverse loop over r with dynamic upper bound ub!
    U = len(tot_by_val)
    ub = m
    best_all = [0] * (m + 1)
    best_val = [[0] * U for _ in range(m + 1)]

    for idx in range(m):
        x = r_val[idx]
        c = r_cnt[idx]
        hi = idx + 1
        if hi >= ub:
            hi = ub - 1
        for r in range(hi, 0, -1):
            bvr = best_val[r]
            p1 = bvr[x]
            p2 = best_all[r - 1]
            cand = (p1 if p1 > p2 else p2) + c
            if cand > p1:
                bvr[x] = cand
            if cand > best_all[r]:
                best_all[r] = cand
                if cand >= need:
                    ub = r
                    if ub == 1:
                        sys.stdout.write("1\n")
                        return

    sys.stdout.write(f"{ub}\n")

if __name__ == "__main__":
    solve()
