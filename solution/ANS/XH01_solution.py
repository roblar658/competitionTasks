import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    k = int(data[0])
    p = int(data[1])
    m = 1 << p
    x_scale = 1 << (32 - p)
    shift = 44
    one_shift = 1 << shift

    # Single tuple table per ASCII char: (mf, cum, xmax, rcp)
    tbl = [None] * 91
    cum = 0
    idx = 2
    for _ in range(k):
        ch = data[idx][0]
        f = int(data[idx + 1])
        tbl[ch] = (m - f, cum, x_scale * f, (one_shift + f - 1) // f)
        cum += f
        idx += 2

    msg = data[idx]
    n = len(msg)
    xs = [65536, 65536, 65536, 65536]
    words = []
    w_append = words.append

    lane = (n - 1) & 3
    for ch in reversed(msg):
        mf, c, xm, rcp = tbl[ch]
        x = xs[lane]
        if x >= xm:
            w_append(x & 0xFFFF)
            x >>= 16
        xs[lane] = x + ((x * rcp) >> shift) * mf + c
        lane = (lane - 1) & 3

    nw = len(words)
    if nw == 0:
        sys.stdout.write(f"{xs[0]} {xs[1]} {xs[2]} {xs[3]} 0\n")
    else:
        words.reverse()
        sys.stdout.write(f"{xs[0]} {xs[1]} {xs[2]} {xs[3]} {nw}\n{' '.join(map(str, words))}\n")


if __name__ == "__main__":
    solve()
