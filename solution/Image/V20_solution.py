from itertools import islice
import sys


def solve() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return

    H = int(tokens[0])
    W = int(tokens[1])
    T = int(tokens[2])

    to_int = {str(i).encode(): i for i in range(256)}
    try:
        pix = list(map(to_int.__getitem__, islice(tokens, 3, None)))
    except KeyError:
        pix = list(map(int, islice(tokens, 3, None)))

    cost_lut = tuple(i if i <= 128 else 256 - i for i in range(256))
    row_cost = []

    # Row 0: b = ul = 0
    prev_row = pix[:W]
    c0 = c1 = c3 = 0
    a = 0
    for val in prev_row:
        c0 += cost_lut[val]
        c1 += cost_lut[(val - a) & 255]
        c3 += cost_lut[(val - (a >> 1)) & 255]
        a = val
    row_cost.append((c0, c1, c0, c3, c1))

    # Rows 1..H-1: single-pass scalar loop computing all 5 filters
    for idx in range(W, H * W, W):
        row = pix[idx : idx + W]
        c0 = c1 = c2 = c3 = c4 = 0
        a = ul = 0
        for val, b in zip(row, prev_row):
            c0 += cost_lut[val]
            c1 += cost_lut[(val - a) & 255]
            c2 += cost_lut[(val - b) & 255]
            c3 += cost_lut[(val - ((a + b) >> 1)) & 255]

            u3 = ul * 3
            ab = a + b
            if a >= b:
                pred = a if u3 <= ab + b else (b if u3 >= ab + a else ul)
            else:
                pred = b if u3 <= ab + a else (a if u3 >= ab + b else ul)
            c4 += cost_lut[(val - pred) & 255]
            a = val
            ul = b

        row_cost.append((c0, c1, c2, c3, c4))
        prev_row = row

    dp = list(row_cost[-1])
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
