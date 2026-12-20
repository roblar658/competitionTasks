import sys

def solve():
    data = sys.stdin.read().split()
    k = int(data[0])
    msg = data[1].encode("ascii")

    freq = [1] * k
    total = k
    low = 0
    high = 0xFFFFFFFF
    pending = 0
    out = []
    append = out.append

    HALF = 0x80000000
    Q1 = 0x40000000
    MASK32 = 0xFFFFFFFF
    MASK31 = 0x7FFFFFFF
    RESCALE = 16384
    _sum = sum

    for ch in msg:
        s = ch - 65
        cum_lo = _sum(freq[:s])
        fs = freq[s]
        rng = high - low + 1
        high = low + (rng * (cum_lo + fs)) // total - 1
        low = low + (rng * cum_lo) // total

        xor = low ^ high
        if xor < HALF:
            sh = 32 - xor.bit_length()
            b0 = low >> 31
            if b0:
                if pending:
                    append("1" + "0" * pending)
                    pending = 0
                else:
                    append("1")
            else:
                if pending:
                    append("0" + "1" * pending)
                    pending = 0
                else:
                    append("0")
            if sh > 1:
                rem = sh - 1
                val = (low >> (32 - sh)) & ((1 << rem) - 1)
                append(f"{val:0{rem}b}")
            low = (low << sh) & MASK32
            high = ((high << sh) | ((1 << sh) - 1)) & MASK32

        e3 = (~low | high) & MASK31
        if e3 < Q1:
            m = 31 - e3.bit_length()
            pending += m
            low = (low << m) & MASK31
            high = ((high << m) | ((1 << m) - 1) | HALF) & MASK32

        freq[s] = fs + 1
        total += 1
        if total == RESCALE:
            freq = [(f + 1) >> 1 for f in freq]
            total = _sum(freq)

    pending += 1
    if low < Q1:
        append("0" + "1" * pending)
    else:
        append("1" + "0" * pending)

    bits = "".join(out)
    sys.stdout.write(f"{len(bits)}\n{bits}\n")

if __name__ == "__main__":
    solve()
