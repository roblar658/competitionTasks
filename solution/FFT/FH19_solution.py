from decimal import Decimal, MAX_EMAX, MIN_EMIN, localcontext
import sys

MOD = 998244353


def poly_mul_slice_dec(p, q, lo, hi):
    lp = len(p)
    lq = len(q)
    total = lp + lq - 1
    w = len(str(min(lp, lq) * (MOD - 1) * (MOD - 1)))
    sp = "".join(f"{x:0{w}d}" for x in p)
    sq = "".join(f"{x:0{w}d}" for x in q)
    with localcontext() as ctx:
        ctx.prec = total * w + 32
        ctx.Emax = MAX_EMAX
        ctx.Emin = MIN_EMIN
        prod = Decimal(sp) * Decimal(sq)
    s = str(prod).zfill(total * w)
    return [int(s[i * w : (i + 1) * w]) % MOD for i in range(lo, hi)]


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    g = [0] + list(map(int, data[1:n]))

    # F(x) = (1 - G(x))^{-1} mod x^n!
    a = [1] + [(MOD - v) if v else 0 for v in g[1:]]

    # Base case O(k^2) directly via recurrence
    base = min(n, 64)
    f = [0] * base
    f[0] = 1
    for i in range(1, base):
        s = 0
        for j in range(1, i + 1):
            s += f[i - j] * g[j]
        f[i] = s % MOD

    cur = base
    while cur < n:
        nxt = min(cur << 1, n)
        need = nxt - cur
        e = poly_mul_slice_dec(a[:nxt], f, cur, nxt)
        r = poly_mul_slice_dec(e, f[:need], 0, need)
        f.extend((MOD - v) if v else 0 for v in r)
        cur = nxt

    sys.stdout.write(" ".join(map(str, f)) + "\n")


if __name__ == "__main__":
    main()
