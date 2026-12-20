import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    a = list(map(int, data[2 : 2 + n]))

    details = []
    stride = 1
    for _ in range(levels):
        sh = stride % n
        b = a[sh:] + a[:sh] if sh else a
        details.append(" ".join(str(u - v) for u, v in zip(a, b)))
        a = [u + v for u, v in zip(a, b)]
        stride <<= 1

    out = [" ".join(map(str, a))]
    out.extend(details)
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
