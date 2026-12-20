import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    k = int(raw[0])
    pb = int(raw[1])
    n = int(raw[2])
    m = 1 << pb
    mask = m - 1

    slot_sym = bytearray(m)
    slot_freq = [0] * m
    slot_bias = [0] * m
    acc = 0
    idx = 3
    for _ in range(k):
        ch = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        slot_sym[acc : acc + f] = bytes([ch]) * f
        slot_freq[acc : acc + f] = [f] * f
        slot_bias[acc : acc + f] = range(f)
        acc += f

    x = int(raw[idx])
    w_cnt = int(raw[idx + 1])
    idx += 2
    words = list(map(int, raw[idx : idx + w_cnt])) if w_cnt else []
    wpos = 0

    out = bytearray(n)
    for i in range(n):
        slot = x & mask
        out[i] = slot_sym[slot]
        x = slot_freq[slot] * (x >> pb) + slot_bias[slot]
        if x < 65536:
            x = (x << 16) | words[wpos]
            wpos += 1

    out.append(10)
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    solve()
