import sys

def solve() -> None:
    it = iter(sys.stdin.buffer.read().split())
    if next(it, None) is None:
        return

    buf = bytearray()
    append = buf.append

    for x in map(int, it):
        while x >= 128:
            append((x & 0x7F) | 0x80)
            x >>= 7
        append(x)

    sys.stdout.write(buf.hex(" ").upper() + "\n")

if __name__ == "__main__":
    solve()
