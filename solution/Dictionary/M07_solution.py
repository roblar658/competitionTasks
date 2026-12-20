import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    table = [bytes([i]) for i in range(128)]
    t_append = table.append
    tlen = 128

    first = int(next(it))
    prev = table[first]
    out = [prev]
    out_append = out.append

    for code in map(int, it):
        if code < tlen:
            entry = table[code]
        else:
            entry = prev + prev[:1]
        out_append(entry)
        t_append(prev + entry[:1])
        tlen += 1
        prev = entry

    out_append(b"\n")
    sys.stdout.buffer.write(b"".join(out))


if __name__ == "__main__":
    main()
