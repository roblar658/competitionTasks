import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    out = bytearray()
    extend = out.extend
    count = 0
    for b in s:
        if 48 <= b <= 57:
            count = count * 10 + (b - 48)
        else:
            extend(bytes((b,)) * count)
            count = 0
    out.append(10)
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    main()
