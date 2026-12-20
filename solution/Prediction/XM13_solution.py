import sys
from operator import sub

def solve():
    data = sys.stdin.read().split()
    x = list(map(int, data[1:]))

    d1 = list(map(sub, x[1:], x))
    d2 = list(map(sub, d1[1:], d1))
    d3 = list(map(sub, d2[1:], d2))
    d4 = map(sub, d3[1:], d3)

    e0 = sum(map(abs, x[4:]))
    e1 = sum(map(abs, d1[3:]))
    e2 = sum(map(abs, d2[2:]))
    e3 = sum(map(abs, d3[1:]))
    e4 = sum(map(abs, d4))

    errs = (e0, e1, e2, e3, e4)
    best_p = 0
    best_e = e0
    for p in range(1, 5):
        if errs[p] < best_e:
            best_e = errs[p]
            best_p = p

    sys.stdout.write(f"{best_p} {best_e}\n{e0} {e1} {e2} {e3} {e4}\n")

if __name__ == "__main__":
    solve()
