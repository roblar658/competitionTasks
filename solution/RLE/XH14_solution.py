from operator import add
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    rt = int(data[0])
    rp = int(data[1])

    if rt < rp:
        sys.stdout.write("0\n")
        return

    t_end = 2 + 2 * rt
    t_ch = data[2:t_end:2]
    t_cnt = data[3:t_end:2]
    p_end = t_end + 2 * rp
    p_ch = data[t_end:p_end:2]
    p_cnt = data[t_end + 1 : p_end : 2]

    if rp == 1:
        pc = p_ch[0]
        pl = int(p_cnt[0])
        ans = 0
        for tc, tl_b in zip(t_ch, t_cnt):
            if tc == pc:
                tl = int(tl_b)
                if tl >= pl:
                    ans += tl - pl + 1
        sys.stdout.write(f"{ans}\n")
        return

    if rp == 2:
        p0c = p_ch[0]
        p1c = p_ch[1]
        p0l = int(p_cnt[0])
        p1l = int(p_cnt[1])
        ans = 0
        for i in range(rt - 1):
            if t_ch[i] == p0c and t_ch[i + 1] == p1c:
                if int(t_cnt[i]) >= p0l and int(t_cnt[i + 1]) >= p1l:
                    ans += 1
        sys.stdout.write(f"{ans}\n")
        return

    # Zero-int() raw-bytes key KMP!
    m = rp - 2
    mid = list(map(add, p_ch[1 : rp - 1], p_cnt[1 : rp - 1]))
    t_mid = list(map(add, t_ch[1 : rt - 1], t_cnt[1 : rt - 1]))

    pi = [0] * m
    k = 0
    for i in range(1, m):
        mi = mid[i]
        while k and mi != mid[k]:
            k = pi[k - 1]
        if mi == mid[k]:
            k += 1
        pi[i] = k

    f_c = p_ch[0]
    f_l = int(p_cnt[0])
    l_c = p_ch[rp - 1]
    l_l = int(p_cnt[rp - 1])
    ans = 0
    q = 0
    for idx, tk in enumerate(t_mid):
        while q and tk != mid[q]:
            q = pi[q - 1]
        if tk == mid[q]:
            q += 1
            if q == m:
                # idx corresponds to t index idx + 1; match spans [idx + 2 - m .. idx + 1]
                left = idx + 1 - m
                right = idx + 2
                if t_ch[left] == f_c and t_ch[right] == l_c:
                    if int(t_cnt[left]) >= f_l and int(t_cnt[right]) >= l_l:
                        ans += 1
                q = pi[q - 1]

    sys.stdout.write(f"{ans}\n")


if __name__ == "__main__":
    solve()
