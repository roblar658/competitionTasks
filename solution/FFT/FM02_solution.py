import sys
from itertools import chain, repeat
from operator import add, mod, mul, sub

MOD = 998244353
ROOT = 3


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    inv = data[0] == b"INV"
    n = int(data[1])
    a = list(map(int, data[2 : 2 + n]))
    if n == 1:
        sys.stdout.write(f"{a[0] % MOD}\n")
        return

    half = n >> 1
    rep_m = repeat(MOD)

    # C-speed bit-reversal table
    rev = [0]
    b = half
    while b:
        rev += list(map(add, rev, repeat(b)))
        b >>= 1
    a = list(map(a.__getitem__, rev))

    if n == 2:
        s = (a[0] + a[1]) % MOD
        d = (a[0] - a[1]) % MOD
        if inv:
            inv2 = (MOD + 1) >> 1
            s = (s * inv2) % MOD
            d = (d * inv2) % MOD
        sys.stdout.write(f"{s} {d}\n")
        return

    # Twiddle tables for Radix-4 Pease DIT NTT
    q = n >> 2
    w = pow(ROOT, (MOD - 1) // n, MOD)
    if inv:
        w = pow(w, MOD - 2, MOD)
    w0 = [1]
    cur = w
    while len(w0) < half:
        w0 += list(map(mod, map(mul, w0, repeat(cur)), rep_m))
        cur = (cur * cur) % MOD

    j_ntt = pow(ROOT, (MOD - 1) >> 2, MOD)
    if inv:
        j_ntt = MOD - j_ntt
    rep_j = repeat(j_ntt)

    w1_base = w0[:q]
    w2_base = w0[0:half:2]
    w3_base = list(map(mod, map(mul, w1_base, w2_base), rep_m))

    bits = n.bit_length() - 1
    if bits & 1:
        # First radix-2 stage (step = half, twiddle = 1)
        t0 = a[0::2]
        t1 = a[1::2]
        a = list(map(mod, map(add, t0, t1), rep_m)) + list(map(mod, map(sub, t0, t1), rep_m))
        step = half >> 2
    else:
        # First radix-4 stage (step = q, all twiddles = 1)
        x0 = a[0::4]
        x1 = a[2::4]
        x2 = a[1::4]
        x3 = a[3::4]
        s0 = list(map(add, x0, x2))
        d0 = list(map(sub, x0, x2))
        s1 = list(map(add, x1, x3))
        d1 = list(map(mod, map(mul, map(sub, x1, x3), rep_j), rep_m))
        a = (
            list(map(mod, map(add, s0, s1), rep_m))
            + list(map(mod, map(add, d0, d1), rep_m))
            + list(map(mod, map(sub, s0, s1), rep_m))
            + list(map(mod, map(sub, d0, d1), rep_m))
        )
        step = q >> 2

    while step >= 1:
        if step > 1:
            rs = repeat(step)
            tw1 = chain.from_iterable(map(repeat, w1_base[::step], rs))
            tw2 = chain.from_iterable(map(repeat, w2_base[::step], rs))
            tw3 = chain.from_iterable(map(repeat, w3_base[::step], rs))
        else:
            tw1 = w1_base
            tw2 = w2_base
            tw3 = w3_base
        x0 = a[0::4]
        x1 = list(map(mod, map(mul, a[2::4], tw1), rep_m))
        x2 = list(map(mod, map(mul, a[1::4], tw2), rep_m))
        x3 = list(map(mod, map(mul, a[3::4], tw3), rep_m))
        s0 = list(map(add, x0, x2))
        d0 = list(map(sub, x0, x2))
        s1 = list(map(add, x1, x3))
        d1 = list(map(mod, map(mul, map(sub, x1, x3), rep_j), rep_m))
        a = (
            list(map(mod, map(add, s0, s1), rep_m))
            + list(map(mod, map(add, d0, d1), rep_m))
            + list(map(mod, map(sub, s0, s1), rep_m))
            + list(map(mod, map(sub, d0, d1), rep_m))
        )
        step >>= 2

    if inv:
        inv_n = pow(n, MOD - 2, MOD)
        a = list(map(mod, map(mul, a, repeat(inv_n)), rep_m))

    sys.stdout.write(" ".join(map(str, a)) + "\n")


if __name__ == "__main__":
    main()
