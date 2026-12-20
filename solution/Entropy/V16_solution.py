import math
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    k = int(raw[0])
    s = [b - 97 for b in raw[1]]
    n = len(s)

    MOD = 1_000_000_007
    MUL = 1_000_003
    log2_tbl = [0.0] + [math.log2(x) for x in range(1, n + 28)]
    bits_arr = tuple(1 << c for c in range(26))

    # Each context node: [mask, u_tot, t_tot, cnt_by_bit_dict]
    ctx0 = [0, 0, 0, {}]
    ctx1: list[list | None] = [None] * 26
    ctx2: list[list | None] = [None] * 676
    ctx3: dict[int, list] = {}
    ctx4: dict[int, list] = {}
    ctx3_get = ctx3.get
    ctx4_get = ctx4.get

    escapes = 0
    bits = 0.0
    h = 0

    h1 = 0
    h2 = 0
    rh = 0
    h3 = 0
    h4 = 0

    for i, ch in enumerate(s):
        bit = bits_arr[ch]
        max_ord = k if k < i else i
        excluded = 0
        coded = False

        # Walk orders from max_ord down to 0
        for ord_i in range(max_ord, -1, -1):
            if ord_i == 0:
                node = ctx0
            elif ord_i == 1:
                node = ctx1[h1]
            elif ord_i == 2:
                node = ctx2[h2]
            elif ord_i == 3:
                node = ctx3_get(h3)
            else:
                node = ctx4_get(h4)

            if node is None:
                continue

            mask = node[0]
            if not mask:
                continue

            if excluded == 0:
                u = node[1]
                t = node[2]
                den = t + u
                if mask & bit:
                    num = node[3][bit]
                    bits += log2_tbl[den] - log2_tbl[num]
                    h = (h * MUL + num) % MOD
                    h = (h * MUL + den) % MOD
                    coded = True
                    break
                else:
                    escapes += 1
                    bits += log2_tbl[den] - log2_tbl[u]
                    h = (h * MUL + u) % MOD
                    h = (h * MUL + den) % MOD
                    excluded = mask
            else:
                avail = mask & ~excluded
                if not avail:
                    continue
                if avail == mask:
                    u = node[1]
                    t = node[2]
                else:
                    u = avail.bit_count()
                    excl_part = mask & excluded
                    cnt_d = node[3]
                    if u <= excl_part.bit_count():
                        t = 0
                        m = avail
                        while m:
                            lsb = m & -m
                            t += cnt_d[lsb]
                            m ^= lsb
                    else:
                        t = node[2]
                        m = excl_part
                        while m:
                            lsb = m & -m
                            t -= cnt_d[lsb]
                            m ^= lsb

                den = t + u
                if avail & bit:
                    num = node[3][bit]
                    bits += log2_tbl[den] - log2_tbl[num]
                    h = (h * MUL + num) % MOD
                    h = (h * MUL + den) % MOD
                    coded = True
                    break
                else:
                    escapes += 1
                    bits += log2_tbl[den] - log2_tbl[u]
                    h = (h * MUL + u) % MOD
                    h = (h * MUL + den) % MOD
                    excluded |= mask

        if not coded:
            rem = 26 - excluded.bit_count()
            bits += log2_tbl[rem]
            h = (h * MUL + 1) % MOD
            h = (h * MUL + rem) % MOD

        # Update all orders 0..=max_ord
        cnt_d = ctx0[3]
        if ctx0[0] & bit:
            cnt_d[bit] += 1
        else:
            ctx0[0] |= bit
            ctx0[1] += 1
            cnt_d[bit] = 1
        ctx0[2] += 1

        if max_ord >= 1:
            node = ctx1[h1]
            if node is None:
                ctx1[h1] = [bit, 1, 1, {bit: 1}]
            else:
                cnt_d = node[3]
                if node[0] & bit:
                    cnt_d[bit] += 1
                else:
                    node[0] |= bit
                    node[1] += 1
                    cnt_d[bit] = 1
                node[2] += 1

            if max_ord >= 2:
                node = ctx2[h2]
                if node is None:
                    ctx2[h2] = [bit, 1, 1, {bit: 1}]
                else:
                    cnt_d = node[3]
                    if node[0] & bit:
                        cnt_d[bit] += 1
                    else:
                        node[0] |= bit
                        node[1] += 1
                        cnt_d[bit] = 1
                    node[2] += 1

                if max_ord >= 3:
                    node = ctx3_get(h3)
                    if node is None:
                        ctx3[h3] = [bit, 1, 1, {bit: 1}]
                    else:
                        cnt_d = node[3]
                        if node[0] & bit:
                            cnt_d[bit] += 1
                        else:
                            node[0] |= bit
                            node[1] += 1
                            cnt_d[bit] = 1
                        node[2] += 1

                    if max_ord >= 4:
                        node = ctx4_get(h4)
                        if node is None:
                            ctx4[h4] = [bit, 1, 1, {bit: 1}]
                        else:
                            cnt_d = node[3]
                            if node[0] & bit:
                                cnt_d[bit] += 1
                            else:
                                node[0] |= bit
                                node[1] += 1
                                cnt_d[bit] = 1
                            node[2] += 1

        # Update rolling hashes for next position
        if k >= 3:
            rh = ((rh << 5) | ch) & 0xFFFFF
            h3 = rh & 0x7FFF
            h4 = rh
        h2 = h1 * 26 + ch
        h1 = ch

    sys.stdout.write(f"{escapes} {bits:.4f} {h}\n")


if __name__ == "__main__":
    solve()
