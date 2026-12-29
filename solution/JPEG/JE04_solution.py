from itertools import compress
import sys


def fmt_block(vals, size_lut):
    toks = []
    append = toks.append
    run = 0
    for v in vals:
        if v == 0:
            run += 1
        else:
            while run >= 16:
                append("15/0")
                run -= 16
            append(f"{run}/{size_lut[v]}")
            run = 0
    if run > 0:
        append("0/0")
    return " ".join(toks)


def main():
    nums = list(map(int, sys.stdin.buffer.read().split()))
    k = nums[0]
    ac = nums[1:]
    n = 63 * k

    size_lut = [0] * 4095
    for v in range(1, 2048):
        s = v.bit_length()
        size_lut[v] = s
        size_lut[-v] = s

    tot_amp = sum(map(size_lut.__getitem__, ac))
    tot_eob = ac[62::63].count(0)
    tot_nz = n - ac.count(0)

    tot_zrl = 0
    blk_end = 0
    prev = -1
    for idx in compress(range(n), ac):
        if idx >= blk_end:
            blk_start = idx - (idx % 63)
            blk_end = blk_start + 63
            run = idx - blk_start
        else:
            run = idx - prev - 1
        if run >= 16:
            tot_zrl += run >> 4
        prev = idx

    first_out = fmt_block(ac[:63], size_lut)
    last_out = first_out if k == 1 else fmt_block(ac[n - 63 :], size_lut)
    tot_tok = tot_nz + tot_zrl + tot_eob
    sys.stdout.write(
        f"{tot_tok} {tot_zrl} {tot_eob} {tot_amp}\n{first_out}\n{last_out}\n"
    )


if __name__ == "__main__":
    main()
