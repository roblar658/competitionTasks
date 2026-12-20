import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    k = int(raw[0])
    n = int(raw[1])
    syms = [0] * k
    clo = [0] * k
    chi = [0] * k
    lut_parts = []
    acc = 0
    idx = 2
    for i in range(k):
        syms[i] = raw[idx][0]
        f = int(raw[idx + 1])
        idx += 2
        clo[i] = acc
        acc += f
        chi[i] = acc
        lut_parts.append(bytes([i]) * f)
    tot = acc
    lut = b"".join(lut_parts)
    bits = raw[idx] + b"0" * 64

    HALF = 0x80000000
    QTR = 0x40000000
    THREE_QTR = 0xC0000000
    MASK32 = 0xFFFFFFFF

    value = int(bits[:32], 2)
    bpos = 32
    blen = len(bits)

    low = 0
    high = MASK32
    out = bytearray(n)

    for pos in range(n):
        rng = high - low + 1
        s = lut[((value - low + 1) * tot - 1) // rng]
        out[pos] = syms[s]
        high = low + (rng * chi[s]) // tot - 1
        low = low + (rng * clo[s]) // tot

        while True:
            if high < HALF:
                low <<= 1
                high = (high << 1) | 1
                b = bits[bpos] - 48 if bpos < blen else 0
                bpos += 1
                value = (value << 1) | b
            elif low >= HALF:
                low = (low - HALF) << 1
                high = ((high - HALF) << 1) | 1
                b = bits[bpos] - 48 if bpos < blen else 0
                bpos += 1
                value = ((value - HALF) << 1) | b
            elif low >= QTR and high < THREE_QTR:
                low = (low - QTR) << 1
                high = ((high - QTR) << 1) | 1
                b = bits[bpos] - 48 if bpos < blen else 0
                bpos += 1
                value = ((value - QTR) << 1) | b
            else:
                break

    out.append(10)
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    solve()
