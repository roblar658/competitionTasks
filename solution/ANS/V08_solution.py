import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    k = int(raw[0])
    pb = int(raw[1])
    m = 1 << pb
    xm_scale = 1 << (32 - pb)
    RCP_BASE = 1 << 44

    tbl = [None] * 91
    acc = 0
    idx = 2
    for _ in range(k):
        ch = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        rcp = (RCP_BASE + f - 1) // f
        tbl[ch] = (rcp, m - f, acc, xm_scale * f)
        acc += f

    msg = raw[idx]
    x = 65536
    words: list[int] = []
    append = words.append

    for rcp, mf, c, xm in map(tbl.__getitem__, msg[::-1]):
        if x >= xm:
            append(x & 0xFFFF)
            x >>= 16
        x += ((x * rcp) >> 44) * mf + c

    if words:
        words.reverse()
        sys.stdout.write(f"{x} {len(words)}\n{' '.join(map(str, words))}\n")
    else:
        sys.stdout.write(f"{x} 0\n")


if __name__ == "__main__":
    solve()
