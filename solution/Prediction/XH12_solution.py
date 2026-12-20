from itertools import islice
from math import log10, sumprod
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    p = int(data[1])
    x = list(map(int, islice(data, 2, 2 + n)))

    r0 = sumprod(x, x)
    r = [r0]
    if p:
        y = x.copy()
        x_pop = x.pop
        y_pop = y.pop
        r_append = r.append
        for _ in range(p):
            x_pop()
            y_pop(0)
            r_append(sumprod(x, y))

    a = [0.0] * (p + 1)
    e = float(r0)
    for m in range(1, p + 1):
        acc = 0.0
        for j in range(1, m):
            acc += a[j] * r[m - j]
        km = (r[m] - acc) / e
        for j in range(1, ((m - 1) >> 1) + 1):
            mj = m - j
            aj = a[j]
            amj = a[mj]
            a[j] = aj - km * amj
            a[mj] = amj - km * aj
        if not (m & 1):
            a[m >> 1] *= 1.0 - km
        a[m] = km
        e *= 1.0 - km * km

    _round = round
    gain_x100 = _round(1000.0 * log10(r0 / e))
    q_str = " ".join(str(_round(1024.0 * a[k])) for k in range(1, p + 1))
    sys.stdout.write(f"{gain_x100}\n{q_str}\n")


if __name__ == "__main__":
    solve()
