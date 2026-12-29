import sys


def solve() -> None:
    toks = sys.stdin.buffer.read().split()
    mr = int(toks[0])
    mc = int(toks[1])
    r0 = int(toks[2])
    r1 = int(toks[3])
    c0 = int(toks[4])
    c1 = int(toks[5])
    L = list(map(int, toks[6:18]))
    dtoks = toks[18:]

    # Build BOTH int-indexed wrap-around cost AND bytes-token cost dict
    # Avoids calling int() on cropped interior MCUs and post-crop MCUs!
    cost = [0] * 4096
    cost[0] = L[0]
    for s in range(1, 12):
        c = L[s] + s
        lo = 1 << (s - 1)
        hi = 1 << s
        if hi > 2047:
            hi = 2047
        for d in range(lo, hi):
            cost[d] = c
            cost[4096 - d] = c

    # Lazy / direct bytes-token -> cost map only for unique byte tokens actually present!
    # At most ~4093 unique tokens (usually far fewer!) vs 60,000 total tokens.
    cost_b = {t: cost[int(t)] for t in set(dtoks)}
    cb_get = cost_b.__getitem__

    orig_bits = sum(map(cb_get, dtoks))

    off0 = (r0 * mc + c0) * 6
    end0 = (r0 * mc + c1) * 6
    cb_g = sum(map(int, dtoks[4:off0:6]))
    cr_g = sum(map(int, dtoks[5:off0:6]))
    y_g = sum(map(int, dtoks[0:off0])) - cb_g - cr_g

    old_y0 = int(dtoks[off0])
    old_cb = int(dtoks[off0 + 4])
    old_cr = int(dtoks[off0 + 5])
    ny0 = y_g + old_y0
    ncb = cb_g + old_cb
    ncr = cr_g + old_cr
    first_mcu = (
        ny0,
        int(dtoks[off0 + 1]),
        int(dtoks[off0 + 2]),
        int(dtoks[off0 + 3]),
        ncb,
        ncr,
    )

    crop_bits = (
        sum(map(cb_get, dtoks[off0:end0]))
        + cost[ny0]
        + cost[ncb]
        + cost[ncr]
        - cost[old_y0]
        - cost[old_cb]
        - cost[old_cr]
    )

    row_step = mc * 6
    w6 = (c1 - c0) * 6
    a_off = end0
    b_off = off0 + row_step
    for _r in range(r0 + 1, r1):
        crop_bits += sum(map(cb_get, dtoks[b_off : b_off + w6]))
        if a_off < b_off:
            cb_g = sum(map(int, dtoks[a_off + 4 : b_off : 6]))
            cr_g = sum(map(int, dtoks[a_off + 5 : b_off : 6]))
            y_g = sum(map(int, dtoks[a_off:b_off])) - cb_g - cr_g
            old_y0 = int(dtoks[b_off])
            old_cb = int(dtoks[b_off + 4])
            old_cr = int(dtoks[b_off + 5])
            ny0 = y_g + old_y0
            ncb = cb_g + old_cb
            ncr = cr_g + old_cr
            crop_bits += (
                cost[ny0]
                + cost[ncb]
                + cost[ncr]
                - cost[old_y0]
                - cost[old_cb]
                - cost[old_cr]
            )
        else:
            ny0 = int(dtoks[b_off])
            ncb = int(dtoks[b_off + 4])
            ncr = int(dtoks[b_off + 5])
        a_off = b_off + w6
        b_off += row_step

    if c1 - c0 == 1:
        off_last = ((r1 - 1) * mc + c0) * 6
        last_mcu = (
            ny0,
            int(dtoks[off_last + 1]),
            int(dtoks[off_last + 2]),
            int(dtoks[off_last + 3]),
            ncb,
            ncr,
        )
    else:
        off_last = ((r1 - 1) * mc + (c1 - 1)) * 6
        last_mcu = list(map(int, dtoks[off_last : off_last + 6]))

    sys.stdout.write(
        f"{orig_bits} {crop_bits}\n"
        f"{first_mcu[0]} {first_mcu[1]} {first_mcu[2]} {first_mcu[3]} {first_mcu[4]} {first_mcu[5]}\n"
        f"{last_mcu[0]} {last_mcu[1]} {last_mcu[2]} {last_mcu[3]} {last_mcu[4]} {last_mcu[5]}\n"
    )


if __name__ == "__main__":
    solve()
