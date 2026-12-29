import sys


def main():
    data = list(map(int, sys.stdin.buffer.read().split()))
    b = data[0]
    o_tone = data[1]
    o_noise = data[2]
    s_up = data[3]
    s_down = data[4]

    base = [0] * b
    t_mask = [0] * b
    smr = [0] * b

    # Forward pass directly over flat data caching base[i] (no max() calls)
    cur = -1000000000
    idx = 5
    for i in range(b):
        ei = data[idx]
        bi = ei - (o_tone if data[idx + 1] else o_noise)
        athi = data[idx + 2]
        idx += 3
        base[i] = bi
        c = cur - s_up
        cur = bi if bi > c else c
        t_mask[i] = cur if cur > athi else athi

    # Backward pass fused with SMR and masked count using cached base[i]
    cur = -1000000000
    masked = 0
    idx = 5 + 3 * b
    for i in range(b - 1, -1, -1):
        idx -= 3
        bi = base[i]
        c = cur - s_down
        cur = bi if bi > c else c
        tm = t_mask[i]
        if cur > tm:
            tm = cur
            t_mask[i] = tm
        s = data[idx] - tm
        smr[i] = s
        if s <= 0:
            masked += 1

    sys.stdout.write(
        f"{masked} {b - masked}\n{' '.join(map(str, t_mask))}\n{' '.join(map(str, smr))}\n"
    )


if __name__ == "__main__":
    main()
