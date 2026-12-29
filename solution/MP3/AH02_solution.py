import sys
from bisect import bisect_left


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    B = data[0]
    R_target = data[1]
    MaxIter = data[2]
    idx = 3

    A_SF = (
        1024, 1448, 2048, 2896, 4096, 5792, 8192, 11585,
        16384, 23170, 32768, 46340, 65536, 92681, 131072, 185363,
    )
    BASE8 = (256, 280, 304, 332, 362, 396, 430, 470)
    D_G = [BASE8[g & 7] << (g >> 3) for g in range(256)]
    D_HALF = [d >> 1 for d in D_G]
    MULTS = (3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191)

    masks = [0] * B
    m_arr = [0] * B
    # Deduplicated sorted positive X values per band with suffix weight sums & prefix w*x^2 sums
    b_vals = []
    b_wts = []
    b_suf_w = []
    b_pref_x2 = []
    b_max = [0] * B
    b_len = [0] * B

    for b in range(B):
        m = data[idx]
        masks[b] = data[idx + 1]
        idx += 2
        m_arr[b] = m
        end = idx + m
        counts = {}
        for x in data[idx:end]:
            if x:
                counts[x] = counts.get(x, 0) + 1
        idx = end
        if counts:
            vs = sorted(counts)
            ws = [counts[x] for x in vs]
            n = len(vs)
            sw = [0] * (n + 1)
            acc = 0
            for i in range(n - 1, -1, -1):
                acc += ws[i]
                sw[i] = acc
            px2 = [0] * (n + 1)
            acc2 = 0
            for i in range(n):
                x = vs[i]
                acc2 += ws[i] * x * x
                px2[i + 1] = acc2
            b_vals.append(vs)
            b_wts.append(ws)
            b_suf_w.append(sw)
            b_pref_x2.append(px2)
            b_max[b] = vs[-1]
            b_len[b] = n
        else:
            b_vals.append(())
            b_wts.append(())
            b_suf_w.append((0,))
            b_pref_x2.append((0,))
            b_max[b] = 0
            b_len[b] = 0

    sf = [0] * B
    sf_overhead = 0
    total_M = sum(m_arr)

    def band_bits(b: int, g: int, s: int) -> int:
        mx = b_max[b]
        if mx == 0:
            return 0
        dh = D_HALF[g]
        a = A_SF[s]
        am1 = a - 1
        t = (dh + am1) // a
        if t > mx:
            return 0
        vs = b_vals[b]
        sw = b_suf_w[b]
        n = b_len[b]
        lo = bisect_left(vs, t)
        bits = 3 * sw[lo]
        for mult in MULTS:
            t = (mult * dh + am1) // a
            if t > mx:
                break
            lo = bisect_left(vs, t, lo, n)
            bits += sw[lo] << 1
        return bits

    def eval_bits(g: int) -> int:
        tot = total_M + sf_overhead
        for b in range(B):
            tot += band_bits(b, g, sf[b])
        return tot

    def band_dist(b: int, g: int, s: int) -> int:
        mx = b_max[b]
        if mx == 0:
            return 0
        d = D_G[g]
        dh = d >> 1
        a = A_SF[s]
        ah = a >> 1
        vs = b_vals[b]
        t1 = (dh + a - 1) // a
        if t1 > mx:
            return b_pref_x2[b][-1]
        lo = bisect_left(vs, t1)
        dist = b_pref_x2[b][lo]
        ws = b_wts[b]
        n = b_len[b]
        for i in range(lo, n):
            x = vs[i]
            q = (x * a + dh) // d
            if q > 8191:
                q = 8191
            diff = x - (q * d + ah) // a
            dist += ws[i] * diff * diff
        return dist

    G = 0
    # Iteration 1: binary search over [0..255]
    bb_cache = [0] * B
    dist_cache = [0] * B
    prev_G = -1
    changed_bands = list(range(B))

    final_iter = 1
    final_G = 0
    final_bits = 0
    final_masked = 0

    for it in range(1, MaxIter + 1):
        if it == 1:
            if eval_bits(0) <= R_target:
                G = 0
            else:
                lo_g, hi_g = 1, 255
                while lo_g < hi_g:
                    mid = (lo_g + hi_g) >> 1
                    if eval_bits(mid) <= R_target:
                        hi_g = mid
                    else:
                        lo_g = mid + 1
                G = lo_g
            cur_bits = total_M + sf_overhead
            for b in range(B):
                bb = band_bits(b, G, sf[b])
                bb_cache[b] = bb
                cur_bits += bb
        else:
            # Incremental update at G = prev_G first!
            for b in changed_bands:
                bb_cache[b] = band_bits(b, G, sf[b])
            cur_bits = total_M + sf_overhead + sum(bb_cache)
            if cur_bits > R_target and G < 255:
                # Galloping search upward from G
                step = 1
                lo_g = G + 1
                hi_g = min(255, G + step)
                while hi_g < 255 and eval_bits(hi_g) > R_target:
                    lo_g = hi_g + 1
                    step <<= 1
                    hi_g = min(255, G + step)
                while lo_g < hi_g:
                    mid = (lo_g + hi_g) >> 1
                    if eval_bits(mid) <= R_target:
                        hi_g = mid
                    else:
                        lo_g = mid + 1
                G = lo_g
                cur_bits = total_M + sf_overhead
                for b in range(B):
                    bb = band_bits(b, G, sf[b])
                    bb_cache[b] = bb
                    cur_bits += bb

        if G != prev_G:
            for b in range(B):
                dist_cache[b] = band_dist(b, G, sf[b])
            prev_G = G
        else:
            for b in changed_bands:
                dist_cache[b] = band_dist(b, G, sf[b])

        U = []
        masked = 0
        for b in range(B):
            if dist_cache[b] <= masks[b]:
                masked += 1
            elif sf[b] < 15:
                U.append(b)

        final_iter = it
        final_G = G
        final_bits = cur_bits
        final_masked = masked

        if not U or it == MaxIter or cur_bits > R_target:
            break

        for b in U:
            if sf[b] == 0:
                sf_overhead += 4
            sf[b] += 1
        changed_bands = U

    sys.stdout.write(f"{final_iter} {final_G} {final_bits} {final_masked}\n")
    sys.stdout.write(" ".join(map(str, sf)) + "\n")


if __name__ == "__main__":
    solve()
