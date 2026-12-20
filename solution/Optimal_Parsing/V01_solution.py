import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    w = int(raw[0])
    max_l_lim = int(raw[1])
    c_lit = int(raw[2])
    c_match = int(raw[3])
    s = raw[4]
    n = len(s)

    if c_match >= max_l_lim * c_lit or n < 3:
        sys.stdout.write(f"{n * c_lit}\n")
        return

    find = s.find
    best_arr = [0] * n
    best = 0
    for i in range(1, n - 1):
        rem = n - i
        max_l = max_l_lim if max_l_lim < rem else rem
        best = best - 1 if best > 2 else 0
        pos = i - w if i > w else 0
        try_len = best + 1 if best >= 2 else 2

        while try_len <= max_l:
            pos = find(s[i : i + try_len], pos, i + try_len - 1)
            if pos == -1:
                break
            while try_len < max_l and s[pos + try_len] == s[i + try_len]:
                try_len += 1
            best = try_len
            try_len += 1
            pos += 1
        best_arr[i] = best

    dp = [0] * (n + 1)
    _min = min
    for i in range(n - 1, -1, -1):
        res = c_lit + dp[i + 1]
        b = best_arr[i]
        if b >= 2:
            cand = c_match + _min(dp[i + 2 : i + b + 1])
            if cand < res:
                res = cand
        dp[i] = res

    sys.stdout.write(f"{dp[0]}\n")


if __name__ == "__main__":
    solve()
