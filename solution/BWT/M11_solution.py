import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    n = len(s)
    if n <= 2:
        s2 = s + s
        shifts = sorted(range(n), key=lambda i: s2[i : i + n])
        last = bytes(s[i - 1] for i in shifts)
        sys.stdout.buffer.write(last + f"\n{shifts.index(0)}\n".encode("ascii"))
        return

    s2 = s + s
    buckets = [[] for _ in range(676)]
    for i in range(n):
        buckets[(s2[i] - 65) * 26 + (s2[i + 1] - 65)].append(i)

    shifts = []
    extend = shifts.extend
    for b in buckets:
        if not b:
            continue
        if len(b) > 1:
            b.sort(key=lambda i: s2[i + 2 : i + n])
        extend(b)

    last = bytes(s[i - 1] for i in shifts)
    primary = shifts.index(0)
    sys.stdout.buffer.write(last + f"\n{primary}\n".encode("ascii"))


if __name__ == "__main__":
    main()
