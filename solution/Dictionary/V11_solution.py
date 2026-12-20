from heapq import heapify, heappop, heappush
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    k = int(data[1])
    val = list(map(int, data[2 : 2 + n]))

    prev = list(range(-1, n - 1))
    nxt = list(range(1, n))
    nxt.append(-1)

    pair_cnt: dict[int, int] = {}
    pair_pos: dict[int, list[int]] = {}
    cnt_get = pair_cnt.get
    pos_get = pair_pos.get

    for i in range(n - 1):
        key = (val[i] << 12) | val[i + 1]
        c = cnt_get(key)
        if c is None:
            pair_cnt[key] = 1
            pair_pos[key] = [i]
        else:
            pair_cnt[key] = c + 1
            pair_pos[key].append(i)

    # True lazy decrease-key heap: only push initial counts & brand-new pairs;
    # re-push decreased pairs lazily when their stale higher count pops!
    heap = [((-c) << 24) | key for key, c in pair_cnt.items() if c >= 2]
    heapify(heap)

    next_id = 1000
    merges: list[str] = []
    m_append = merges.append
    cur_len = n
    _heappop = heappop
    _heappush = heappush

    while len(merges) < k and heap:
        best_key = -1
        while heap:
            entry = _heappop(heap)
            c = -(entry >> 24)
            key = entry & 0xFFFFFF
            cur = cnt_get(key, 0)
            if cur == c:
                if cur >= 2:
                    best_key = key
                    break
            elif cur >= 2 and cur < c:
                _heappush(heap, ((-cur) << 24) | key)
        if best_key == -1:
            break

        a = best_key >> 12
        b = best_key & 0xFFF
        positions = pair_pos.pop(best_key)
        if len(positions) > 1:
            positions.sort()

        new_id = next_id
        next_id += 1
        m_append(f"{a} {b} {new_id}")

        # Only brand-new pairs (involving new_id) can increase in count!
        new_keys: list[int] = []
        nk_append = new_keys.append
        new_hi = new_id << 12
        pair_cnt[best_key] = 0

        for pos in positions:
            if val[pos] != a:
                continue
            r = nxt[pos]
            if r == -1 or val[r] != b:
                continue

            l = prev[pos]
            rr = nxt[r]

            if l != -1:
                lp = (val[l] << 12) | a
                pair_cnt[lp] -= 1
            if rr != -1:
                rp = (b << 12) | val[rr]
                pair_cnt[rp] -= 1

            val[pos] = new_id
            val[r] = -1
            cur_len -= 1
            nxt[pos] = rr
            if rr != -1:
                prev[rr] = pos

            if l != -1:
                nlp = (val[l] << 12) | new_id
                plist = pos_get(nlp)
                if plist is None:
                    pair_pos[nlp] = [l]
                    pair_cnt[nlp] = 1
                    nk_append(nlp)
                else:
                    plist.append(l)
                    pair_cnt[nlp] += 1
            if rr != -1:
                nrp = new_hi | val[rr]
                plist = pos_get(nrp)
                if plist is None:
                    pair_pos[nrp] = [pos]
                    pair_cnt[nrp] = 1
                    nk_append(nrp)
                else:
                    plist.append(pos)
                    pair_cnt[nrp] += 1

        for key in new_keys:
            c = pair_cnt[key]
            if c >= 2:
                _heappush(heap, ((-c) << 24) | key)

    final_seq: list[str] = []
    f_append = final_seq.append
    idx = 0
    while idx < n and val[idx] == -1:
        idx += 1
    while idx != -1:
        f_append(str(val[idx]))
        idx = nxt[idx]

    out = [f"{len(merges)} {cur_len}"]
    out.extend(merges)
    out.append(" ".join(final_seq))
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
