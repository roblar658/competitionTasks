import sys
from math import log2

def solve():
    data = sys.stdin.read().split()
    k = int(data[0])
    p = list(map(int, data[1:1 + k]))
    q = list(map(int, data[1 + k:1 + 2 * k]))

    sp = float(sum(p))
    sq = float(sum(q))
    hpq = 0.0
    kl = 0.0
    for pi, qi in zip(p, q):
        pf = pi / sp
        qf = qi / sq
        hpq -= pf * log2(qf)
        kl += pf * log2(pf / qf)

    if kl < 0.0:
        kl = 0.0
    sys.stdout.write(f"{round(1000.0 * hpq)} {round(1000.0 * kl)}\n")

if __name__ == "__main__":
    solve()
