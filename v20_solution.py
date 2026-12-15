import sys
from itertools import islice
from operator import getitem


def solve() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return

    H = int(tokens[0])
    W = int(tokens[1])
    T = int(tokens[2])

    # Raskere parsing enn map(int, ...) for 0..255 (fallback ved uvanlig format)
    to_int = {str(i).encode(): i for i in range(256)}
    try:
        pix = list(map(to_int.__getitem__, islice(tokens, 3, None)))
    except KeyError:
        pix = list(map(int, islice(tokens, 3, None)))

    # 2D-LUT-er bygd med 256 C-slices (< 0.1 ms), gir null heap-allokering per piksel:
    # lut2d[v][p] = min((v - p) % 256, 256 - ((v - p) % 256))
    # avg2d[a][b] = (a + b) >> 1
    base = tuple(i if i <= 128 else 256 - i for i in range(256))
    base2 = base + base
    lut2d = tuple(base2[256 - v : 512 - v] for v in range(256))
    half = tuple(i >> 1 for i in range(512))
    avg2d = tuple(half[a : a + 256] for a in range(256))

    lut0_get = base.__getitem__
    lut2d_get = lut2d.__getitem__
    avg2d_get = avg2d.__getitem__
    avg0_get = avg2d[0].__getitem__

    # Rad 0 (prev_row = 0 => Up == None og Paeth == Sub)
    prev_row = pix[:W]
    row_luts = list(map(lut2d_get, prev_row))
    left = [0, *prev_row]
    c0 = sum(map(lut0_get, prev_row))
    c1 = sum(map(getitem, row_luts, left))
    c3 = sum(map(getitem, row_luts, map(avg0_get, left)))
    row_cost = [(c0, c1, c0, c3, c1)]

    # Rad 1..H-1
    for idx in range(W, H * W, W):
        row = pix[idx : idx + W]
        row_luts = list(map(lut2d_get, row))
        left = [0, *row]

        c0 = sum(map(lut0_get, row))
        c1 = sum(map(getitem, row_luts, left))
        c2 = sum(map(getitem, row_luts, prev_row))
        c3 = sum(map(getitem, row_luts, map(getitem, map(avg2d_get, prev_row), left)))

        # Forenklet Paeth uten abs()/subtraksjon:
        # for a >= b: 3*ul <= a+2b -> a, 3*ul >= 2a+b -> b, ellers ul (symmetrisk for a < b)
        a = ul = 0
        c4 = 0
        for val, b, rlut in zip(row, prev_row, row_luts):
            u3 = ul * 3
            ab = a + b
            if a >= b:
                if u3 <= ab + b:
                    c4 += rlut[a]
                elif u3 >= ab + a:
                    c4 += rlut[b]
                else:
                    c4 += rlut[ul]
            else:
                if u3 <= ab + a:
                    c4 += rlut[b]
                elif u3 >= ab + b:
                    c4 += rlut[a]
                else:
                    c4 += rlut[ul]
            a = val
            ul = b

        row_cost.append((c0, c1, c2, c3, c4))
        prev_row = row

    # Baklengs DP i O(5 * H)
    dp = row_cost[-1]
    next_filter = [None] * H

    for r in range(H - 2, -1, -1):
        best_val = min(dp)
        best_f = dp.index(best_val)
        switch_cost = best_val + T
        rc = row_cost[r]

        new_dp = [0] * 5
        nf_row = [0] * 5
        for f in range(5):
            stay = dp[f]
            if stay < switch_cost or (stay == switch_cost and f <= best_f):
                new_dp[f] = rc[f] + stay
                nf_row[f] = f
            else:
                new_dp[f] = rc[f] + switch_cost
                nf_row[f] = best_f
        dp = new_dp
        next_filter[r] = nf_row

    best_total = min(dp)
    curr_f = dp.index(best_total)

    seq = [curr_f]
    for r in range(H - 1):
        curr_f = next_filter[r][curr_f]
        seq.append(curr_f)

    sys.stdout.write(f"{best_total}\n{' '.join(map(str, seq))}\n")


if __name__ == "__main__":
    solve()
