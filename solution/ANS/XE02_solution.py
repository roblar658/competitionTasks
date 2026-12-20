import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    p = int(raw[0])
    k = int(raw[1])
    x = int(raw[2])
    n = int(raw[3])
    m = 1 << p
    mask = m - 1

    lut = [None] * m
    cum = 0
    idx = 4
    for _ in range(k):
        ch = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        entry = (ch, f, cum)
        lut[cum:cum + f] = [entry] * f
        cum += f

    out = bytearray(n)
    for pos in range(n - 1, -1, -1):
        slot = x & mask
        ch, f, c = lut[slot]
        out[pos] = ch
        x = f * (x >> p) + (slot - c)

    sys.stdout.buffer.write(out + f"\n{x}\n".encode())


if __name__ == "__main__":
    solve()
