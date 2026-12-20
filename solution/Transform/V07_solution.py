import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    m = int(data[0])
    n = int(data[1])
    seq = list(map(int, data[2 : 2 + n]))

    # 256-bit word bitsets + tiny Fenwick trees over word counts (max ~392 entries!)
    # Uses C int.bit_count() for intra-word prefix sums -> ~3x fewer Python iterations.
    SHIFT = 8
    MASK = 255
    nb_o = (m >> SHIFT) + 1
    nb_f = (n >> SHIFT) + 1
    w_o = [0] * nb_o
    w_f = [0] * nb_f
    sz_o = nb_o + 1
    sz_f = nb_f + 1
    bit_o = [0] * sz_o
    bit_f = [0] * sz_f
    pos = [0] * (m + 1)

    bits1 = tuple(1 << i for i in range(256))
    masks = tuple((1 << i) - 1 for i in range(256))

    moved = 0
    ts = 0
    prev_sym = -1
    out = [0] * n

    for idx_i, sym in enumerate(seq):
        if sym == prev_sym:
            continue
        prev_sym = sym
        p = pos[sym]
        if p == 0:
            s0 = sym - 1
            b = s0 >> SHIFT
            rem = (w_o[b] & masks[s0 & MASK]).bit_count()
            k = b
            while k:
                rem += bit_o[k]
                k &= k - 1
            out[idx_i] = moved + s0 - rem

            w_o[b] |= bits1[s0 & MASK]
            k = b + 1
            while k < sz_o:
                bit_o[k] += 1
                k += k & -k
            moved += 1
        else:
            p0 = p - 1
            b = p0 >> SHIFT
            le = (w_f[b] & masks[(p0 & MASK)]).bit_count() + 1
            k = b
            while k:
                le += bit_f[k]
                k &= k - 1
            out[idx_i] = moved - le

            w_f[b] ^= bits1[p0 & MASK]
            k = b + 1
            while k < sz_f:
                bit_f[k] -= 1
                k += k & -k

        ts += 1
        pos[sym] = ts
        t0 = ts - 1
        bt = t0 >> SHIFT
        w_f[bt] |= bits1[t0 & MASK]
        k = bt + 1
        while k < sz_f:
            bit_f[k] += 1
            k += k & -k

    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    solve()
