import sys
from itertools import islice


def main():
    it = map(int, sys.stdin.buffer.read().split())
    t_cnt = next(it)
    s = next(it)
    r_max = next(it)

    res = 0
    starved = 0
    total_deficit = 0
    total_wasted = 0
    max_res = 0
    sum_mdb = 0
    xor_hash = 0

    head_n = 20 if t_cnt > 20 else t_cnt
    mdb_head = []
    t1 = 0

    # Head frames (first min(T, 20))
    for d, m in islice(zip(it, it), head_n):
        t1 += 1
        mdb_head.append(res)
        sum_mdb += res
        avail = res + s
        if avail < d:
            if avail < m:
                starved += 1
                total_deficit += m - avail
            xor_hash ^= avail * t1
            res = 0
        else:
            rem = avail - d
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d * t1

    # 4x-unrolled streaming bulk loop (zero list allocation, 4x fewer loop headers)
    rem_n = t_cnt - head_n
    blocks = rem_n >> 2
    for d0, m0, d1, m1, d2, m2, d3, m3 in islice(
        zip(it, it, it, it, it, it, it, it), blocks
    ):
        # Frame +1
        sum_mdb += res
        avail = res + s
        if avail < d0:
            if avail < m0:
                starved += 1
                total_deficit += m0 - avail
            xor_hash ^= avail * (t1 + 1)
            res = 0
        else:
            rem = avail - d0
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d0 * (t1 + 1)

        # Frame +2
        sum_mdb += res
        avail = res + s
        if avail < d1:
            if avail < m1:
                starved += 1
                total_deficit += m1 - avail
            xor_hash ^= avail * (t1 + 2)
            res = 0
        else:
            rem = avail - d1
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d1 * (t1 + 2)

        # Frame +3
        sum_mdb += res
        avail = res + s
        if avail < d2:
            if avail < m2:
                starved += 1
                total_deficit += m2 - avail
            xor_hash ^= avail * (t1 + 3)
            res = 0
        else:
            rem = avail - d2
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d2 * (t1 + 3)

        # Frame +4
        t1 += 4
        sum_mdb += res
        avail = res + s
        if avail < d3:
            if avail < m3:
                starved += 1
                total_deficit += m3 - avail
            xor_hash ^= avail * t1
            res = 0
        else:
            rem = avail - d3
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d3 * t1

    # Tail (0..3 frames)
    for d, m in zip(it, it):
        t1 += 1
        sum_mdb += res
        avail = res + s
        if avail < d:
            if avail < m:
                starved += 1
                total_deficit += m - avail
            xor_hash ^= avail * t1
            res = 0
        else:
            rem = avail - d
            if rem > r_max:
                total_wasted += rem - r_max
                res = r_max
                max_res = r_max
            else:
                res = rem
                if rem > max_res:
                    max_res = rem
            xor_hash ^= d * t1

    sys.stdout.write(
        f"{starved} {total_deficit} {total_wasted} {max_res} {res}\n"
        f"{sum_mdb} {xor_hash}\n"
        f"{' '.join(map(str, mdb_head))}\n"
    )


if __name__ == "__main__":
    main()
