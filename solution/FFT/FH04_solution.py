from decimal import Decimal, MAX_EMAX, MIN_EMIN, localcontext
import sys

MOD = 998244353


def poly_mul_slice_dec(p, q, lo, hi):
    """Exact polynomial product (p * q)[lo:hi] mod MOD via libmpdec C-FNT."""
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


def poly_inv_quad(a, k):
    inv0 = pow(a[0], MOD - 2, MOD)
    b = [0] * k
    b[0] = inv0
    for i in range(1, k):
        s = 0
        for j in range(1, i + 1):
            s += a[j] * b[i - j]
        b[i] = ((-s) % MOD) * inv0 % MOD
    return b


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    a = list(map(int, data[1 : n + 1]))

    base = min(n, 64)
    b = poly_inv_quad(a, base)
    cur = base
    while cur < n:
        nxt = min(cur << 1, n)
        need = nxt - cur
        e = poly_mul_slice_dec(a[:nxt], b, cur, nxt)
        r = poly_mul_slice_dec(e, b[:need], 0, need)
        b.extend((MOD - v) if v else 0 for v in r)
        cur = nxt

    sys.stdout.write(" ".join(map(str, b)) + "\n")


if __name__ == "__main__":
    main()
