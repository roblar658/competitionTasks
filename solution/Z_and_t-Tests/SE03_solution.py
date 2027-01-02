import sys
from math import sqrt


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    mode = lines[0].strip()
    hdr = lines[1].split()
    n = int(hdr[0])
    if mode == b"ONE":
        mu0 = float(hdr[1])
        t_crit = float(hdr[2])
        it = map(float, lines[2].split())
        x0 = next(it)
        s1 = 0.0
        s2 = 0.0
        for x in it:
            u = x - x0
            s1 += u
            s2 += u * u
        mean_u = s1 / n
        mean_w = (x0 - mu0) + mean_u
        ss = s2 - s1 * mean_u
    else:
        t_crit = float(hdr[1])
        it = zip(map(float, lines[2].split()), map(float, lines[3].split()))
        x0, y0 = next(it)
        w0 = y0 - x0
        s1 = 0.0
        s2 = 0.0
        for x, y in it:
            u = (y - x) - w0
            s1 += u
            s2 += u * u
        mean_u = s1 / n
        mean_w = w0 + mean_u
        ss = s2 - s1 * mean_u

    df = n - 1
    s_w = sqrt(ss / df)
    se = s_w / sqrt(n)
    t_stat = mean_w / se
    d = mean_w / s_w
    dec = "REJECT" if abs(t_stat) > t_crit else "KEEP"

    mean_w += 0.0
    t_stat += 0.0
    d += 0.0
    sys.stdout.write(
        f"{mean_w:.4f} {s_w:.4f} {se:.4f}\n"
        f"{t_stat:.4f} {df} {d:.4f}\n"
        f"{dec}\n"
    )


if __name__ == "__main__":
    solve()
