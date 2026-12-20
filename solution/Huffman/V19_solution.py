from bisect import bisect_right
from operator import neg
import sys


def solve() -> None:
    w = list(map(neg, map(int, sys.stdin.buffer.read().split())))
    if not w:
        return

    n = -w[0]
    if n == 1:
        sys.stdout.write(f"{-w[1]}\n")
        return

    INF = 1 << 58
    w.append(-INF)

    e = [-INF, w[2]]
    o = [w[1]]
    e_append = e.append
    o_append = o.append
    e_pop = e.pop
    o_pop = o.pop
    br = bisect_right

    todo = []
    todo_append = todo.append
    todo_pop = todo.pop

    m = 3
    ptr = 3
    i = 2
    neg_total = 0

    for _ in range(n - 1):
        while True:
            if i == m - 1:
                if m & 1:
                    o_append(w[ptr])
                else:
                    e_append(w[ptr])
                m += 1
                ptr += 1

            p = i >> 1
            if i & 1:
                if e[p] >= e[p + 1]:
                    ns = e[p] + o[p]
                    neg_total += ns
                    m -= 1
                    if o[p - 1] <= ns:
                        if i == m - 1:
                            o[-1] = e_pop()
                            e[-1] = ns
                        else:
                            e_pop(p)
                            o_pop(p)
                            e[p:], o[p:] = [ns] + o[p:], e[p:]
                        if e[p - 1] >= ns:
                            todo_append(m - (i - 1))
                            i -= 2
                        else:
                            i -= 1
                        break
                    e_pop(p)
                    o_pop(p)
                    if e[p - 1] <= ns:
                        k = p - 1
                        e[p:], o[k:] = o[k:], [ns] + e[p:]
                        if k and o[k - 1] >= ns:
                            todo_append(m - (i - 1))
                            i = k << 1
                        else:
                            i -= 1
                        break
                    ke = br(e, ns, 0, p - 1) - 1
                    ko = br(o, ns, 0, p - 1) - 1
                    if ke > ko:
                        e[ke + 1 :], o[ke:] = o[ke:], [ns] + e[ke + 1 :]
                        if ke and o[ke - 1] >= ns:
                            todo_append(m - (i - 1))
                            i = ke << 1
                        else:
                            i -= 1
                    else:
                        e[ko + 1 :], o[ko + 1 :] = [ns] + o[ko + 1 :], e[ko + 1 :]
                        if e[ko] >= ns:
                            todo_append(m - (i - 1))
                            i = (ko << 1) | 1
                        else:
                            i -= 1
                    break
            else:
                if o[p - 1] >= o[p]:
                    ns = o[p - 1] + e[p]
                    neg_total += ns
                    m -= 1
                    if e[p - 1] <= ns:
                        if i == m - 1:
                            e[-1] = o_pop()
                            o[-1] = ns
                        else:
                            o_pop(p - 1)
                            e_pop(p)
                            e[p:], o[p - 1 :] = o[p - 1 :], [ns] + e[p:]
                        if p > 1 and o[p - 2] >= ns:
                            todo_append(m - (i - 1))
                            i -= 2
                        elif p > 1:
                            i -= 1
                        elif todo:
                            i = m - todo_pop()
                        break
                    o_pop(p - 1)
                    e_pop(p)
                    if o[p - 2] <= ns:
                        k = p - 2
                        e[k + 1 :], o[k + 1 :] = [ns] + o[k + 1 :], e[k + 1 :]
                        if e[k] >= ns:
                            todo_append(m - (i - 1))
                            i = (k << 1) | 1
                        else:
                            i -= 1
                        break
                    ke = br(e, ns, 0, p - 1) - 1
                    ko = br(o, ns, 0, p - 2) - 1
                    if ke > ko:
                        e[ke + 1 :], o[ke:] = o[ke:], [ns] + e[ke + 1 :]
                        if ke and o[ke - 1] >= ns:
                            todo_append(m - (i - 1))
                            i = ke << 1
                        else:
                            i -= 1
                    else:
                        e[ko + 1 :], o[ko + 1 :] = [ns] + o[ko + 1 :], e[ko + 1 :]
                        if e[ko] >= ns:
                            todo_append(m - (i - 1))
                            i = (ko << 1) | 1
                        else:
                            i -= 1
                    break

            if todo:
                i = m - todo_pop()
            else:
                i += 1

    sys.stdout.write(f"{-neg_total}\n")


if __name__ == "__main__":
    solve()
