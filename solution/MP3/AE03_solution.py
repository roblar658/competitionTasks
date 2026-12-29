from math import sumprod
import sys


def main():
    lines = sys.stdin.buffer.read().replace(b"-", b"").splitlines()
    b_cnt, p_ms = map(int, lines[0].split())
    p_ms_scaled = 1000 * p_ms

    ks = [int(lines[1 + (i << 1)]) for i in range(b_cnt)]
    vals = list(map(int, b" ".join(lines[2 : 2 + (b_cnt << 1) : 2]).split()))

    total_energy_x2 = sumprod(vals, vals) << 1
    it = iter(vals)
    maxs = list(map(max, it, it))

    modes = []
    ms_bands = 0
    total_lr = 0
    total_chosen = 0
    _sum = sum

    p = 0
    for k in ks:
        q = p + k
        lr_scaled = 1000 * _sum(vals[p << 1 : q << 1])
        ms_scaled = p_ms_scaled + 1414 * _sum(maxs[p:q])
        p = q
        total_lr += lr_scaled
        if ms_scaled < lr_scaled:
            modes.append("M")
            ms_bands += 1
            total_chosen += ms_scaled
        else:
            modes.append("L")
            total_chosen += lr_scaled

    sys.stdout.write(
        f"{''.join(modes)}\n{ms_bands} {total_lr} {total_chosen} {total_energy_x2}\n"
    )


if __name__ == "__main__":
    main()
