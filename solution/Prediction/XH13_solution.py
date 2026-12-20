import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    R = data[0]
    C = data[1]

    # Zero-indexing scalar-shift GAP with reused adjacent differences + >>1/>>2 floor div
    r_nn = [0] * (C + 1)
    r_n = [0] * (C + 1)
    total_l1 = 0
    zero_cnt = 0
    _abs = abs

    off = 2
    for _ in range(R):
        row = data[off : off + C]
        off += C
        r_n_s = r_n[1:]
        r_nn_s = r_nn[1:]

        w = 0
        nw = 0
        n = r_n[0]
        d_w_ww = 0
        d_n_nw = n
        d_n_nn = _abs(n - r_nn[0])

        for cur, ne, nne in zip(row, r_n_s, r_nn_s):
            d_ne_n = _abs(ne - n)
            d_w_nw = _abs(w - nw)
            d_ne_nne = _abs(ne - nne)
            diff = (d_w_ww + d_n_nw + d_ne_n) - (d_w_nw + d_n_nn + d_ne_nne)

            if diff > 80:
                pred = n
            elif diff < -80:
                pred = w
            else:
                base = ((w + n) >> 1) + ((ne - nw) >> 2)
                if diff > 32:
                    pred = (base + n) >> 1
                elif diff < -32:
                    pred = (base + w) >> 1
                elif diff > 8:
                    pred = (3 * base + n) >> 2
                elif diff < -8:
                    pred = (3 * base + w) >> 2
                else:
                    pred = base

            if pred < 0:
                pred = 0
            elif pred > 255:
                pred = 255

            e = cur - pred
            if e == 0:
                zero_cnt += 1
            elif e > 0:
                total_l1 += e
            else:
                total_l1 -= e

            d_w_ww = _abs(cur - w)
            w = cur
            nw = n
            n = ne
            d_n_nw = d_ne_n
            d_n_nn = d_ne_nne

        r_nn = r_n
        r_n = row + [0]

    sys.stdout.write(f"{total_l1} {zero_cnt}\n")


if __name__ == "__main__":
    solve()
