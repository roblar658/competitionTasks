import sys


def merge_runs(runs):
    merged = []
    for ch, cnt in runs:
        if merged and merged[-1][0] == ch:
            merged[-1] = (ch, merged[-1][1] + cnt)
        else:
            merged.append((ch, cnt))
    return merged


def build_suffixes(runs):
    occ = {}
    suffixes = [None] * (len(runs) + 1)
    for idx, (ch, cnt) in enumerate(runs, 1):
        lst = occ.setdefault(ch, [])
        lst.append((idx - 1, cnt))
        acc = 0
        suf = []
        for p, c in reversed(lst):
            acc += c
            suf.append((p, acc))
        suffixes[idx] = suf
    return suffixes


def solve():
    tokens = sys.stdin.read().split()
    if not tokens:
        return

    it = iter(tokens)
    r_a = int(next(it))
    r_b = int(next(it))

    runs_a = merge_runs([(next(it), int(next(it))) for _ in range(r_a)])
    runs_b = merge_runs([(next(it), int(next(it))) for _ in range(r_b)])

    n = len(runs_a)
    m = len(runs_b)

    suffix_a = build_suffixes(runs_a)
    suffix_b = build_suffixes(runs_b)

    dp = [[0] * (m + 1) for _ in range(n + 1)]

    for i in range(1, n + 1):
        ch_a = runs_a[i - 1][0]
        row_i = dp[i]
        row_prev = dp[i - 1]
        suf_a = suffix_a[i]

        for j in range(1, m + 1):
            best = row_prev[j]
            if row_i[j - 1] > best:
                best = row_i[j - 1]

            if ch_a == runs_b[j - 1][0]:
                suf_b = suffix_b[j]
                for p, ca in suf_a:
                    dp_p = dp[p]
                    for q, cb in suf_b:
                        val = dp_p[q] + (ca if ca < cb else cb)
                        if val > best:
                            best = val

            row_i[j] = best

    print(dp[n][m])


if __name__ == "__main__":
    solve()
