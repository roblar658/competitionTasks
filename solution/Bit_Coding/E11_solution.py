import sys


def main() -> None:
    raw = sys.stdin.read().lstrip().split(None, 1)[1]
    data = bytes.fromhex(raw)
    s128 = tuple(map(str, range(128)))
    if max(data) < 128:
        sys.stdout.buffer.write((" ".join(map(s128.__getitem__, data)) + "\n").encode("ascii"))
        return
    out: list[str] = []
    append = out.append
    val = 0
    shift = 0
    for b in data:
        if b < 128:
            if shift:
                append(str(val | (b << shift)))
                val = 0
                shift = 0
            else:
                append(s128[b])
        else:
            val |= (b & 127) << shift
            shift += 7
    sys.stdout.buffer.write((" ".join(out) + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
