import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    if n == 1:
        sys.stdout.buffer.write(data[1] + b"\n")
        return
    step = n - 1
    out: list[bytes] = []
    extend = out.extend
    for s in range(2 * n - 1):
        if s & 1 == 0:
            r0 = s if s < n else step
            start = 1 + r0 * step + s
            c1 = s if s < n else step
            stop = (s - c1) * step + s
            extend(data[start:stop:-step])
        else:
            c0 = s if s < n else step
            start = 1 + (s - c0) * step + s
            r1 = s if s < n else step
            stop = 2 + r1 * step + s
            extend(data[start:stop:step])
    sys.stdout.buffer.write(b" ".join(out) + b"\n")


if __name__ == "__main__":
    main()
