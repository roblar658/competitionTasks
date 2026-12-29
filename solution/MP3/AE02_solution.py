import math
import sys

EDGES = (
    100, 200, 300, 400, 510, 630, 770, 920,
    1080, 1270, 1480, 1720, 2000, 2320, 2700, 3150,
    3700, 4400, 5300, 6400, 7700, 9500, 12000, 15500,
)


def main():
    toks = sys.stdin.buffer.read().split()
    fs = int(toks[0])
    n = int(toks[1])
    n2 = n << 1
    fsm1 = fs - 1

    energies = [0] * 24
    best_b = -1
    best_num = 0
    best_den = 1
    lo = 0
    for b, edge in enumerate(EDGES):
        hi = (n2 * edge + fsm1) // fs
        if hi > n:
            hi = n
        cnt = hi - lo
        if cnt > 0:
            if cnt == 1:
                v = int(toks[2 + lo])
                if v > 0:
                    energies[b] = v
                    if best_b < 0 or best_den > best_num:
                        best_b = b
                        best_num = 1
                        best_den = 1
            else:
                seg = tuple(map(int, toks[2 + lo : 2 + hi]))
                e = sum(seg)
                if e > 0:
                    energies[b] = e
                    num = max(seg) * cnt
                    if best_b < 0 or num * best_den > best_num * e:
                        best_b = b
                        best_num = num
                        best_den = e
            lo = hi

    g = math.gcd(best_num, best_den)
    sys.stdout.write(
        " ".join(map(str, energies)) + f"\n{best_b} {best_num // g} {best_den // g}\n"
    )


if __name__ == "__main__":
    main()
