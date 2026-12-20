import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    k_max = int(raw[0])
    s = raw[1]
    n = len(s)
    k_lim = k_max if k_max < n else n
    if k_lim == n:
        sys.stdout.write("0\n")
        return

    rle_cost = [0] + [1] + [2] * 8 + [3] * 90 + [4] * 200
    INF = 1000000

    dp = [[0] * (k_lim + 1)]
    pos_by_ch: list[list[int]] = [[] for _ in range(91)]

    for i in range(1, n + 1):
        ch = s[i - 1]
        pos_list = pos_by_ch[ch]
        pos_list.append(i - 1)

        prev_row = dp[i - 1]
        cur = [INF] + prev_row[:k_lim] if k_lim else [INF]

        plen = len(pos_list)
        for idx_p in range(plen - 1, -1, -1):
            p = pos_list[idx_p]
            same = plen - idx_p
            diff = (i - 1 - p) - (same - 1)
            if diff > k_lim:
                break
            cost = rle_cost[same]
            if idx_p > 0 and pos_list[idx_p - 1] == p - 1 and rle_cost[same + 1] == cost:
                continue
            src = dp[p]
            for k in range(diff, k_lim + 1):
                cand = src[k - diff] + cost
                if cand < cur[k]:
                    cur[k] = cand

        dp.append(cur)

    sys.stdout.write(f"{dp[n][k_lim]}\n")


if __name__ == "__main__":
    solve()
