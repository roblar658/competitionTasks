from operator import add
import sys


def main():
    nums = list(map(int, sys.stdin.buffer.read().split()))
    R = nums[0]
    C = nums[1]

    r_lut = tuple(((512 * x) << 20) + (45139 - 173 * x) for x in range(256))
    g_lut = tuple(((110419 - 429 * x) << 20) + (86445 - 339 * x) for x in range(256))
    b_lut = tuple(((21165 - 83 * x) << 20) + (512 * x) for x in range(256))
    clmp = tuple(range(256)) + (255,)

    packed = list(
        map(
            add,
            map(add, map(r_lut.__getitem__, nums[2::3]), map(g_lut.__getitem__, nums[3::3])),
            map(b_lut.__getitem__, nums[4::3]),
        )
    )

    tot_cb = 0
    tot_cr = 0
    best_sse = -1
    best_br = 0
    best_bc = 0
    hr = R >> 1
    c2 = C << 1

    for br in range(hr):
        r0 = br * c2
        r1 = r0 + C
        r2 = r1 + C
        bc = 0
        for p0, p1, p2, p3 in zip(
            packed[r0:r1:2], packed[r0 + 1 : r1 : 2], packed[r1:r2:2], packed[r1 + 1 : r2 : 2]
        ):
            cb0 = clmp[(p0 >> 10) & 0x3FF]
            cb1 = clmp[(p1 >> 10) & 0x3FF]
            cb2 = clmp[(p2 >> 10) & 0x3FF]
            cb3 = clmp[(p3 >> 10) & 0x3FF]
            avg_cb = (cb0 + cb1 + cb2 + cb3 + 2) >> 2
            d0 = cb0 - avg_cb
            d1 = cb1 - avg_cb
            d2 = cb2 - avg_cb
            d3 = cb3 - avg_cb
            scb = d0 * d0 + d1 * d1 + d2 * d2 + d3 * d3

            cr0 = clmp[p0 >> 30]
            cr1 = clmp[p1 >> 30]
            cr2 = clmp[p2 >> 30]
            cr3 = clmp[p3 >> 30]
            avg_cr = (cr0 + cr1 + cr2 + cr3 + 2) >> 2
            e0 = cr0 - avg_cr
            e1 = cr1 - avg_cr
            e2 = cr2 - avg_cr
            e3 = cr3 - avg_cr
            scr = e0 * e0 + e1 * e1 + e2 * e2 + e3 * e3

            tot_cb += scb
            tot_cr += scr
            blk = scb + scr
            if blk > best_sse:
                best_sse = blk
                best_br = br
                best_bc = bc
            bc += 1

    sys.stdout.write(f"{tot_cb} {tot_cr} {best_br} {best_bc} {best_sse}\n")


if __name__ == "__main__":
    main()
