import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    d = int(data[0])
    s = data[1]

    num_ctx = 1 << d
    mask = num_ctx - 1
    c0_arr = [1] * num_ctx
    tot_arr = [2] * num_ctx
    ctx = 0

    low = 0
    high = 0xFFFFFFFF
    pending = 0
    HALF = 0x80000000
    QTR = 0x40000000
    THREE_QTR = 0xC0000000

    out = bytearray()
    out_append = out.append
    out_extend = out.extend

    for ch in s:
        c0 = c0_arr[ctx]
        tot = tot_arr[ctx]
        split = low + ((high - low + 1) * c0) // tot - 1
        if ch == 48:
            high = split
            c0 += 1
        else:
            low = split + 1

        while True:
            if high < HALF:
                out_append(48)
                if pending:
                    out_extend(b"1" * pending)
                    pending = 0
                low <<= 1
                high = (high << 1) | 1
            elif low >= HALF:
                out_append(49)
                if pending:
                    out_extend(b"0" * pending)
                    pending = 0
                low = (low - HALF) << 1
                high = ((high - HALF) << 1) | 1
            elif low >= QTR and high < THREE_QTR:
                pending += 1
                low = (low - QTR) << 1
                high = ((high - QTR) << 1) | 1
            else:
                break

        tot += 1
        if tot == 1024:
            tot = 512 + (c0 & 1)
            c0 = (c0 + 1) >> 1
        c0_arr[ctx] = c0
        tot_arr[ctx] = tot
        ctx = ((ctx << 1) | (ch - 48)) & mask

    pending += 1
    if low < QTR:
        out_append(48)
        out_extend(b"1" * pending)
    else:
        out_append(49)
        out_extend(b"0" * pending)

    write = sys.stdout.buffer.write
    write(f"{len(out)}\n".encode())
    write(out)
    write(b"\n")


if __name__ == "__main__":
    solve()
