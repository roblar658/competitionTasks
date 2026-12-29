import sys
from operator import mul


def main():
    toks = sys.stdin.buffer.read().split()
    inv = toks[0] == b"INV"
    b_cnt = int(toks[1])
    nums = list(map(int, toks[2:]))

    cs = nums[0:16:2]
    ss = [-x for x in nums[1:16:2]] if inv else nums[1:16:2]
    v = nums[16:]

    total_e_before = sum(map(mul, v, v))
    nb = b_cnt - 1
    e_low_diff = [0] * nb
    total_e_diff = 0
    lim = nb * 18

    # Column-wise strided pass: for each i=0..7 process all B-1 boundaries together
    for i in range(8):
        ci = cs[i]
        si = ss[i]
        lows = v[17 - i : lim : 18]
        highs = v[18 + i :: 18]
        for b in range(nb):
            xl = lows[b]
            xh = highs[b]
            nl = (ci * xl - si * xh + 8192) >> 14
            nh = (si * xl + ci * xh + 8192) >> 14
            dl = nl * nl - xl * xl
            e_low_diff[b] += dl
            total_e_diff += dl + nh * nh - xh * xh

    best_b = 0
    best_delta = -1
    for b, dl in enumerate(e_low_diff):
        d = -dl if dl < 0 else dl
        if d > best_delta:
            best_delta = d
            best_b = b

    off = best_b * 18
    row = v[off : off + 18]
    if best_b > 0:
        prev = off - 18
        for i in range(8):
            row[i] = (ss[i] * v[prev + 17 - i] + cs[i] * row[i] + 8192) >> 14
    nxt = off + 18
    for i in range(8):
        row[17 - i] = (cs[i] * row[17 - i] - ss[i] * v[nxt + i] + 8192) >> 14

    sys.stdout.write(
        f"{best_b} {best_delta}\n{total_e_before} {total_e_before + total_e_diff}\n{' '.join(map(str, row))}\n"
    )


if __name__ == "__main__":
    main()
