import sys
import numpy as np


def solve() -> None:
    raw = sys.stdin.buffer.read()
    if not raw:
        return

    h_b, w_b, t_b, rest = raw.split(None, 3)
    H, W, T = int(h_b), int(w_b), int(t_b)

    # Parser pikslene direkte fra bytes til int16 med forhåndsallokert størrelse
    P = np.fromstring(rest, dtype=np.int16, count=H * W, sep=" ").reshape(H, W)

    # Én samlet (5, H, W) int16-buffer unngår ekstra matriseallokeringer og np.stack
    preds = np.zeros((5, H, W), dtype=np.int16)
    preds[1, :, 1:] = P[:, :-1]             # a (Sub)
    preds[2, 1:, :] = P[:-1, :]             # b (Up)
    preds[3] = (preds[1] + preds[2]) >> 1   # Average
    preds[4, 1:, 1:] = P[:-1, :-1]          # ul midlertidig lagret i preds[4]

    # In-place Paeth uten å beregne p = a + b - ul
    a = preds[1]
    b = preds[2]
    ul = preds[4]
    da = b - ul
    db = a - ul
    pa = np.abs(da)
    pb = np.abs(db)
    pc = np.abs(da + db)
    np.copyto(ul, b, where=(pb <= pc))
    np.copyto(ul, a, where=(pa <= pb) & (pa <= pc))

    # Toer-komplement trunkering til uint8 gir (P - preds) % 256 uten & 255,
    # og 256-byte LUT erstatter np.minimum(res, 256 - res)
    idx = np.arange(256, dtype=np.int16)
    lut = np.minimum(idx, 256 - idx).astype(np.uint8)
    row_cost = lut[(P - preds).astype(np.uint8)].sum(axis=2, dtype=np.int64).T.tolist()

    # Baklengs DP i O(5 * H)
    dp = row_cost[-1]
    next_filter = [[0] * 5 for _ in range(H)]

    for r in range(H - 2, -1, -1):
        best_val = min(dp)
        best_f = dp.index(best_val)
        switch_cost = best_val + T
        rc = row_cost[r]

        new_dp = [0] * 5
        nf_row = next_filter[r]
        for f in range(5):
            stay = dp[f]
            if stay < switch_cost or (stay == switch_cost and f <= best_f):
                new_dp[f] = rc[f] + stay
                nf_row[f] = f
            else:
                new_dp[f] = rc[f] + switch_cost
                nf_row[f] = best_f
        dp = new_dp

    best_total = min(dp)
    curr_f = dp.index(best_total)

    seq = [curr_f]
    for r in range(H - 1):
        curr_f = next_filter[r][curr_f]
        seq.append(curr_f)

    sys.stdout.write(f"{best_total}\n{' '.join(map(str, seq))}\n")


if __name__ == "__main__":
    solve()
