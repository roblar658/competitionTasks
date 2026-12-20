import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    k = int(raw[0])
    clo = [0] * 91
    chi = [0] * 91
    acc = 0
    idx = 1
    for _ in range(k):
        ch = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        clo[ch] = acc
        acc += f
        chi[ch] = acc
    tot = acc
    msg = raw[idx]

    HALF = 0x80000000
    QTR = 0x40000000
    THREE_QTR = 0xC0000000
    MASK32 = 0xFFFFFFFF
    MASK31 = 0x7FFFFFFF

    pairs = [None] * 91
    for ch in range(65, 91):
        pairs[ch] = (clo[ch], chi[ch])

    bin_lut = [[""]]
    for length in range(1, 9):
        bin_lut.append([f"{v:0{length}b}" for v in range(1 << length)])

    low = 0
    high = MASK32
    pending = 0
    out: list[str] = []
    append = out.append

    for c_lo, c_hi in map(pairs.__getitem__, msg):
        rng = high - low + 1
        high = low + (rng * c_hi) // tot - 1
        low = low + (rng * c_lo) // tot

        diff = low ^ high
        if diff < HALF:
            sh = 32 - diff.bit_length()
            top = low >> (32 - sh)
            if sh == 1:
                if pending:
                    append(("1" + "0" * pending) if top else ("0" + "1" * pending))
                    pending = 0
                else:
                    append("1" if top else "0")
            else:
                first = top >> (sh - 1)
                rem_len = sh - 1
                rem_bits = top & ((1 << rem_len) - 1)
                if rem_len <= 8:
                    tail = bin_lut[rem_len][rem_bits]
                else:
                    tail = f"{rem_bits:0{rem_len}b}"
                if pending:
                    append((("1" + "0" * pending) if first else ("0" + "1" * pending)) + tail)
                    pending = 0
                else:
                    append(("1" if first else "0") + tail)
            low = (low << sh) & MASK32
            high = ((high << sh) | ((1 << sh) - 1)) & MASK32

        if low >= QTR and high < THREE_QTR:
            e_lo = 31 - (low ^ MASK31).bit_length()
            e_hi = 31 - (high - HALF).bit_length()
            e = e_lo if e_lo < e_hi else e_hi
            pending += e
            low = (low << e) & MASK31
            high = HALF | (((high << e) | ((1 << e) - 1)) & MASK31)

    pending += 1
    if low < QTR:
        append("0" + "1" * pending)
    else:
        append("1" + "0" * pending)

    sys.stdout.write("".join(out) + "\n")


if __name__ == "__main__":
    solve()
