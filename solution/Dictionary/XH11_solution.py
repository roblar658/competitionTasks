from collections import defaultdict
import sys


def solve() -> None:
    s = sys.stdin.buffer.read().strip()
    n = len(s)
    if n == 0:
        return
    if n == 1:
        sys.stdout.write(f"0 1\n{s[0] - 65}\n")
        return

    # Intrusive DLL + endpoint run-length tracking + O(1) Bucketed Priority Queue!
    sym = [c - 65 for c in s]
    prev = [i - 1 for i in range(n)]
    nxt = [i + 1 for i in range(n)]
    nxt[n - 1] = -1

    rlen = [1] * n
    run_other = list(range(n))

    cnt = defaultdict(int)
    occ = defaultdict(list)

    i = 0
    while i < n:
        c = sym[i]
        j = i + 1
        while j < n and sym[j] == c:
            j += 1
        L = j - i
        rlen[i] = L
        rlen[j - 1] = L
        run_other[i] = j - 1
        run_other[j - 1] = i
        if L >= 2:
            key = (c << 16) | c
            cnt[key] += L >> 1
            occ[key].append(i)
        if j < n:
            key = (c << 16) | sym[j]
            cnt[key] += 1
            occ[key].append(j - 1)
        i = j

    max_f = (n >> 1) + 1
    buckets = [set() for _ in range(max_f + 1)]
    cur_max = 0
    for k, c in cnt.items():
        if c >= 2:
            buckets[c].add(k)
            if c > cur_max:
                cur_max = c

    def update_cnt(key: int, delta: int) -> None:
        nonlocal cur_max
        old_c = cnt[key]
        new_c = old_c + delta
        cnt[key] = new_c
        if old_c >= 2:
            buckets[old_c].discard(key)
        if new_c >= 2:
            buckets[new_c].add(key)
            if new_c > cur_max:
                cur_max = new_c

    num_rules = 0
    seq_len = n

    while cur_max >= 2:
        bkt = buckets[cur_max]
        while cur_max >= 2 and not bkt:
            cur_max -= 1
            bkt = buckets[cur_max]
        if cur_max < 2:
            break

        best_key = min(bkt)
        bkt.remove(best_key)
        ba = best_key >> 16
        bb = best_key & 0xFFFF
        R = 26 + num_rules
        num_rules += 1
        cnt[best_key] = 0

        raw_occ = occ.pop(best_key)
        raw_occ.sort()

        if ba != bb:
            last_u = -1
            for u in raw_occ:
                if u == last_u:
                    continue
                last_u = u
                if sym[u] != ba:
                    continue
                v = nxt[u]
                if v == -1 or sym[v] != bb:
                    continue

                p = prev[u]
                if p != -1:
                    sp = sym[p]
                    if sp == ba:
                        old_L = rlen[u]
                        start_r = run_other[u]
                        new_L = old_L - 1
                        rlen[start_r] = new_L
                        rlen[p] = new_L
                        run_other[start_r] = p
                        run_other[p] = start_r
                        if (old_L & 1) == 0:
                            update_cnt((ba << 16) | ba, -1)
                    else:
                        update_cnt((sp << 16) | ba, -1)

                q = nxt[v]
                if q != -1:
                    sq = sym[q]
                    if sq == bb:
                        old_L = rlen[v]
                        end_r = run_other[v]
                        new_L = old_L - 1
                        rlen[q] = new_L
                        rlen[end_r] = new_L
                        run_other[q] = end_r
                        run_other[end_r] = q
                        k_bb = (bb << 16) | bb
                        if (old_L & 1) == 0:
                            update_cnt(k_bb, -1)
                        if new_L >= 2:
                            occ[k_bb].append(q)
                    else:
                        update_cnt((bb << 16) | sq, -1)

                nxt[u] = q
                if q != -1:
                    prev[q] = u
                sym[v] = -1
                sym[u] = R
                seq_len -= 1

                if p != -1:
                    sp = sym[p]
                    if sp == R:
                        old_L = rlen[p]
                        start_r = run_other[p]
                        new_L = old_L + 1
                        rlen[start_r] = new_L
                        rlen[u] = new_L
                        run_other[start_r] = u
                        run_other[u] = start_r
                        k_rr = (R << 16) | R
                        if (new_L & 1) == 0:
                            update_cnt(k_rr, 1)
                        if old_L == 1:
                            occ[k_rr].append(start_r)
                    else:
                        rlen[u] = 1
                        run_other[u] = u
                        k_pr = (sp << 16) | R
                        update_cnt(k_pr, 1)
                        occ[k_pr].append(p)
                else:
                    rlen[u] = 1
                    run_other[u] = u

                if q != -1:
                    k_rq = (R << 16) | sym[q]
                    update_cnt(k_rq, 1)
                    occ[k_rq].append(u)
        else:
            last_u = -1
            for u in raw_occ:
                if u == last_u:
                    continue
                last_u = u
                if sym[u] != ba:
                    continue
                p = prev[u]
                if p != -1 and sym[p] == ba:
                    continue
                v0 = nxt[u]
                if v0 == -1 or sym[v0] != ba:
                    continue

                L = rlen[u]
                pairs = L >> 1
                rem = L & 1

                if p != -1:
                    update_cnt((sym[p] << 16) | ba, -1)

                cur = u
                last_r = u
                for _ in range(pairs):
                    y = nxt[cur]
                    after_y = nxt[y]
                    sym[cur] = R
                    sym[y] = -1
                    nxt[cur] = after_y
                    if after_y != -1:
                        prev[after_y] = cur
                    last_r = cur
                    cur = after_y
                seq_len -= pairs

                after = nxt[last_r]
                if rem == 0:
                    if after != -1:
                        update_cnt((ba << 16) | sym[after], -1)
                else:
                    rlen[after] = 1
                    run_other[after] = after

                rlen[u] = pairs
                rlen[last_r] = pairs
                run_other[u] = last_r
                run_other[last_r] = u
                if pairs >= 2:
                    k_rr = (R << 16) | R
                    update_cnt(k_rr, pairs >> 1)
                    occ[k_rr].append(u)

                if p != -1:
                    k_pr = (sym[p] << 16) | R
                    update_cnt(k_pr, 1)
                    occ[k_pr].append(p)
                if after != -1:
                    k_rq = (R << 16) | sym[after]
                    update_cnt(k_rq, 1)
                    occ[k_rq].append(last_r)

    res = []
    cur = 0
    while cur != -1:
        res.append(str(sym[cur]))
        cur = nxt[cur]

    sys.stdout.write(f"{num_rules} {seq_len}\n{' '.join(res)}\n")


if __name__ == "__main__":
    solve()
