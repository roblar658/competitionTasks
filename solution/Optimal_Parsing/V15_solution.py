import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    w = int(raw[0])
    b_off = int(raw[1])
    b_len = int(raw[2])
    s = raw[3]
    n = len(s)

    match_bits = 1 + b_off + b_len
    min_mlen = (match_bits + 8) // 9
    if min_mlen < 3:
        min_mlen = 3
    if min_mlen > 18 or n <= min_mlen:
        sys.stdout.write(f"{9 * n} {n}\n")
        return

    # 3-byte trigram hash-chain (32768 buckets via 5-bit mask, handles A-Z and '_') + backward DP
    head = [-1] * 32768
    prev = [-1] * n
    best_arr = [0] * n

    for i in range(n - 2):
        code = ((s[i] & 31) << 10) | ((s[i + 1] & 31) << 5) | (s[i + 2] & 31)
        win_start = i - w if i > w else 0
        rem = n - i
        max_l = 18 if 18 < rem else rem
        best = 0
        p = head[code]
        while p >= win_start:
            if best < 3 or s[p + best] == s[i + best]:
                if best < 3 or s[p + 3 : p + best] == s[i + 3 : i + best]:
                    ml = best if best >= 3 else 3
                    while ml < max_l and s[p + ml] == s[i + ml]:
                        ml += 1
                    if ml > best:
                        best = ml
                        if best == max_l:
                            break
            p = prev[p]
        best_arr[i] = best
        prev[i] = head[code]
        head[code] = i

    lit_step = (9 << 13) | 1
    match_step = (match_bits << 13) | 1
    dp = [0] * (n + 1)
    _min = min

    for i in range(n - 1, -1, -1):
        res = lit_step + dp[i + 1]
        b = best_arr[i]
        if b >= min_mlen:
            cand = match_step + _min(dp[i + min_mlen : i + b + 1])
            if cand < res:
                res = cand
        dp[i] = res

    ans = dp[0]
    sys.stdout.write(f"{ans >> 13} {ans & 8191}\n")


if __name__ == "__main__":
    solve()
