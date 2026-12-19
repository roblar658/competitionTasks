import math
import sys
from heapq import heapify, heappop, heapreplace


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    n = int(data[0])
    h_cost = int(data[2])
    s_str = data[3]

    if h_cost == 0:
        print(n)
        return

    _heapify = heapify
    _heappop = heappop
    _heapreplace = heapreplace

    def huffman_bits(cnt: list[int], distinct: int, length: int, max_f: int) -> int:
        if distinct <= 2:
            return length
        if distinct == 3:
            return (length << 1) - max_f
        h = [x for x in cnt if x]
        if distinct == 4:
            h.sort()
            return (length << 1) if h[0] + h[1] > h[3] else 3 * length - (h[3] << 1) - h[2]
        _heapify(h)
        total = 0
        for _ in range(distinct - 1):
            m_val = _heappop(h) + h[0]
            total += m_val
            _heapreplace(h, m_val)
        return total

    # Remap brukte tegn og run-length-kod strengen
    cmap = [-1] * 26
    actual_a = 0
    rchar: list[int] = []
    rlen: list[int] = []
    total_cnt: list[int] = []

    prev = -1
    for ch in s_str:
        raw = ord(ch) - 65
        c = cmap[raw]
        if c == -1:
            c = actual_a
            cmap[raw] = c
            actual_a += 1
            total_cnt.append(0)
        total_cnt[c] += 1
        if c == prev:
            rlen[-1] += 1
        else:
            rchar.append(c)
            rlen.append(1)
            prev = c

    # O(N) hurtigvei: én blokk er garantert optimal
    total_h = huffman_bits(total_cnt, actual_a, n, max(total_cnt))
    if total_h - n <= h_cost:
        print(total_h + h_cost)
        return

    m = len(rchar)
    pref_len = [0] * (m + 1)
    acc = 0
    for k in range(m):
        acc += rlen[k]
        pref_len[k + 1] = acc

    log2 = math.log2
    xlogx = [0.0] + [k * log2(k) for k in range(1, n + 1)]

    dp = [0] * (m + 1)
    base_lb = [0] * (m + 1)
    dp[1] = h_cost + rlen[0]
    base_lb[1] = dp[1]

    pref_cnt = [0] * actual_a
    pref_cnt[rchar[0]] = rlen[0]
    pref_distinct = 1
    pref_max_f = rlen[0]

    for i in range(2, m + 1):
        c1 = rchar[i - 1]
        l1 = rlen[i - 1]

        p_old = pref_cnt[c1]
        p_new = p_old + l1
        pref_cnt[c1] = p_new
        if not p_old:
            pref_distinct += 1
        if p_new > pref_max_f:
            pref_max_f = p_new

        plen = pref_len[i]
        pref_h = huffman_bits(pref_cnt, pref_distinct, plen, pref_max_f)
        if pref_h - plen <= h_cost:
            dp[i] = pref_h + h_cost
            base_lb[i] = h_cost + plen
            continue

        best_minus_h = dp[i - 1] + l1
        if pref_h < best_minus_h:
            best_minus_h = pref_h

        if base_lb[i - 1] + l1 >= best_minus_h:
            dp[i] = best_minus_h + h_cost
            b2 = h_cost + plen
            base_lb[i] = best_minus_h if best_minus_h > b2 else b2
            continue

        cnt = [0] * actual_a
        cnt[c1] = l1
        distinct = 1
        max_f = l1
        length = l1
        sum_flogf = xlogx[l1]
        lb = l1

        for j in range(i - 2, 0, -1):
            c = rchar[j]
            rl = rlen[j]
            old = cnt[c]
            new = old + rl
            cnt[c] = new
            if not old:
                distinct += 1
            if new > max_f:
                max_f = new
            length += rl
            sum_flogf += xlogx[new] - xlogx[old]
            lb += rl

            dp_j = dp[j]
            if distinct <= 2:
                if base_lb[j] + length >= best_minus_h:
                    break
                cand = dp_j + length
                if cand < best_minus_h:
                    best_minus_h = cand
                if base_lb[j] + length >= best_minus_h:
                    break
            elif distinct == 3:
                h_val = (length << 1) - max_f
                lb = h_val
                if base_lb[j] + h_val >= best_minus_h:
                    break
                cand = dp_j + h_val
                if cand < best_minus_h:
                    best_minus_h = cand
                if base_lb[j] + h_val >= best_minus_h:
                    break
            else:
                two_l = length << 1
                lb2 = two_l - max_f
                if lb2 > lb:
                    lb = lb2
                ent_lb = int(xlogx[length] - sum_flogf + 0.999999)
                if ent_lb > lb:
                    lb = ent_lb

                blb_j = base_lb[j]
                if blb_j + lb >= best_minus_h:
                    break

                if dp_j + lb < best_minus_h:
                    # Ekstra skjevhetsgrense før eksakt Huffman
                    lb_skew = length + int(
                        xlogx[length - max_f] + xlogx[max_f] - sum_flogf + 0.999999
                    )
                    if lb_skew > two_l:
                        lb_skew = two_l
                    if lb_skew > lb:
                        lb = lb_skew
                        if blb_j + lb >= best_minus_h:
                            break
                        if dp_j + lb >= best_minus_h:
                            continue

                    h = [x for x in cnt if x]
                    if distinct == 4:
                        h.sort()
                        h_val = (
                            two_l
                            if h[0] + h[1] > h[3]
                            else 3 * length - (h[3] << 1) - h[2]
                        )
                    else:
                        _heapify(h)
                        h_val = 0
                        for _ in range(distinct - 1):
                            m_val = _heappop(h) + h[0]
                            h_val += m_val
                            _heapreplace(h, m_val)

                    lb = h_val
                    cand = dp_j + h_val
                    if cand < best_minus_h:
                        best_minus_h = cand
                    if blb_j + h_val >= best_minus_h:
                        break

        dp[i] = best_minus_h + h_cost
        b2 = h_cost + plen
        base_lb[i] = best_minus_h if best_minus_h > b2 else b2

    print(dp[m])


if __name__ == "__main__":
    solve()
