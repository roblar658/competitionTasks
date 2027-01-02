import sys
from math import sqrt


def _stats(line: bytes, n: int) -> tuple[float, float]:
    it = map(float, line.split())
    x0 = next(it)
    s1 = 0.0
    s2 = 0.0
    for x in it:
        u = x - x0
        s1 += u
        s2 += u * u
    mean_u = s1 / n
    return x0 + mean_u, s2 - s1 * mean_u


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    n1_s, n2_s = lines[0].split()
    n1 = int(n1_s)
    n2 = int(n2_s)

    m1, ss1 = _stats(lines[1], n1)
    m2, ss2 = _stats(lines[2], n2)

    df1 = n1 - 1
    df2 = n2 - 1
    df_pool = df1 + df2
    s1_sq = ss1 / df1
    s2_sq = ss2 / df2
    sp_sq = (ss1 + ss2) / df_pool

    diff = m1 - m2
    t_pool = diff / sqrt(sp_sq * (1.0 / n1 + 1.0 / n2))

    v1 = s1_sq / n1
    v2 = s2_sq / n2
    vsum = v1 + v2
    t_welch = diff / sqrt(vsum)
    nu = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2)

    t_diff = abs(t_pool - t_welch)
    df_loss = df_pool - nu
    if df_loss < 0.0:
        df_loss = 0.0

    t_pool += 0.0
    t_welch += 0.0
    t_diff += 0.0
    df_loss += 0.0
    sys.stdout.write(
        f"{t_pool:.4f} {df_pool}\n"
        f"{t_welch:.4f} {nu:.4f}\n"
        f"{t_diff:.4f} {df_loss:.4f}\n"
    )


if __name__ == "__main__":
    solve()
