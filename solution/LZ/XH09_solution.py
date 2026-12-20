import sys


def solve() -> None:
    s = sys.stdin.buffer.read().strip()
    n = len(s)
    if n == 0:
        return
    if n == 1:
        sys.stdout.write("1 0 0\n")
        return

    # Suffix Automaton (dict transitions) + O(N) two-pointer LPF walk
    # Pre-size lists to 2*n for zero reallocations
    max_st = 2 * n
    trans = [{} for _ in range(max_st)]
    link = [-1] * max_st
    slen = [0] * max_st
    fpos = [-1] * max_st

    last = 0
    sz = 1
    for i, ch in enumerate(s):
        cur = sz
        sz += 1
        slen[cur] = slen[last] + 1
        fpos[cur] = i
        p = last
        while p != -1:
            tp = trans[p]
            if ch in tp:
                break
            tp[ch] = cur
            p = link[p]
        if p == -1:
            link[cur] = 0
        else:
            q = trans[p][ch]
            if slen[p] + 1 == slen[q]:
                link[cur] = q
            else:
                clone = sz
                sz += 1
                slen[clone] = slen[p] + 1
                trans[clone] = trans[q].copy()
                link[clone] = link[q]
                fpos[clone] = fpos[q]
                while p != -1:
                    tp = trans[p]
                    if tp.get(ch) != q:
                        break
                    tp[ch] = clone
                    p = link[p]
                link[q] = clone
                link[cur] = clone
        last = cur

    # Two-pointer walk to compute LPF[0..n-1] in O(N)
    lpf = [0] * n
    state = 0
    r = 0
    cur_len = 0
    max_lpf = 0
    sum_lpf = 0

    for i in range(n):
        if r < i:
            r = i
        while r < n:
            nxt = trans[state][s[r]]
            if fpos[nxt] < r:
                state = nxt
                r += 1
                cur_len += 1
            else:
                break
        lpf[i] = cur_len
        if cur_len > max_lpf:
            max_lpf = cur_len
        sum_lpf += cur_len
        if cur_len > 0:
            cur_len -= 1
            if cur_len == slen[link[state]]:
                state = link[state]

    factors = 0
    pos = 0
    while pos < n:
        factors += 1
        step = lpf[pos]
        pos += step if step > 0 else 1

    sys.stdout.write(f"{factors} {max_lpf} {sum_lpf}\n")


if __name__ == "__main__":
    solve()
