from decimal import Decimal, MAX_EMAX, MIN_EMIN, localcontext
import sys

MOD = 998244353


def poly_mul_slice(a: list[int], b: list[int], lo: int, hi: int, ctx) -> list[int]:
    """Exact polynomial product (a * b)[lo:hi] mod MOD via libmpdec C-FNT Kronecker substitution."""
    out_len = hi - lo
    if out_len <= 0 or not a or not b:
        return [0] * max(out_len, 0)
    la = len(a)
    lb = len(b)
    if la > hi:
        a = a[:hi]
        la = hi
    if lb > hi:
        b = b[:hi]
        lb = hi

    # Fast schoolbook path for tiny polynomials
    if min(la, lb) <= 28:
        if la < lb:
            a, b = b, a
            la, lb = lb, la
        res = [0] * out_len
        for j, bj in enumerate(b):
            if bj:
                i_lo = lo - j
                if i_lo < 0:
                    i_lo = 0
                i_hi = hi - j
                if i_hi > la:
                    i_hi = la
                if i_lo < i_hi:
                    off = j - lo
                    for i in range(i_lo, i_hi):
                        res[i + off] += a[i] * bj
        return [v % MOD for v in res]

    max_sum = min(la, lb) * (MOD - 1) * (MOD - 1)
    w = len(str(max_sum))
    fmt = f"{{:0{w}d}}".format
    sa = "".join(map(fmt, reversed(a)))
    sb = "".join(map(fmt, reversed(b)))

    ctx.prec = (la + lb) * w + 16
    prod_str = str(Decimal(sa) * Decimal(sb))
    if prod_str == "0":
        return [0] * out_len

    hi_chars = hi * w
    if len(prod_str) < hi_chars:
        s = prod_str.rjust(hi_chars, "0")
    else:
        s = prod_str[-hi_chars:]

    sub_s = s[: out_len * w]
    return [int(sub_s[pos : pos + w]) % MOD for pos in range(out_len * w - w, -1, -w)]


def poly_inv(b: list[int], n: int, ctx) -> list[int]:
    """Sieveking-Kung middle-product Newton-Raphson polynomial inverse mod x^n."""
    g = [pow(b[0], MOD - 2, MOD)]
    cur = 1
    while cur < n:
        nxt = cur << 1
        if nxt > n:
            nxt = n
        need = nxt - cur
        e = poly_mul_slice(b[:nxt], g, cur, nxt, ctx)
        t = poly_mul_slice(g[:need], e, 0, need, ctx)
        g.extend((MOD - v) if v else 0 for v in t)
        cur = nxt
    return g


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    n = data[0]
    m = data[1]
    a = data[2 : 2 + n]
    b = data[2 + n : 2 + n + m]

    if m == 1:
        inv = pow(b[0], MOD - 2, MOD)
        q = [(v * inv) % MOD for v in a]
        sys.stdout.write(" ".join(map(str, q)) + "\n0\n")
        return

    l_len = n - m + 1
    if m <= 24 or l_len <= 24:
        # Fast schoolbook division when either divisor or quotient is tiny
        inv_lead = pow(b[-1], MOD - 2, MOD)
        rem = a[:]
        q = [0] * l_len
        mm1 = m - 1
        for i in range(n - 1, mm1 - 1, -1):
            coef = (rem[i] * inv_lead) % MOD
            base = i - mm1
            q[base] = coef
            if coef:
                for j in range(mm1):
                    rem[base + j] = (rem[base + j] - coef * b[j]) % MOD
        r = rem[:mm1]
        sys.stdout.write(" ".join(map(str, q)) + "\n" + " ".join(map(str, r)) + "\n")
        return

    with localcontext() as ctx:
        ctx.Emax = MAX_EMAX
        ctx.Emin = MIN_EMIN

        a_rev = a[-1 : n - l_len - 1 : -1] if l_len < n else a[::-1]
        b_rev = b[::-1]
        b_rev_inv = poly_inv(b_rev, l_len, ctx)
        q_rev = poly_mul_slice(a_rev, b_rev_inv, 0, l_len, ctx)
        q = q_rev[::-1]

        mm1 = m - 1
        qb = poly_mul_slice(q[:mm1], b[:mm1], 0, mm1, ctx)
        r = [(a[i] - qb[i]) % MOD for i in range(mm1)]

    sys.stdout.write(" ".join(map(str, q)) + "\n" + " ".join(map(str, r)) + "\n")


if __name__ == "__main__":
    solve()
