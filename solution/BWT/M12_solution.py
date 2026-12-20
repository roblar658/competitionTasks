import sys


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    l = tokens[0]
    primary = int(tokens[1])
    n = len(l)

    pos = [0] * 91
    s = 0
    l_count = l.count
    for c in range(65, 91):
        pos[c] = s
        s += l_count(c)

    fl = [0] * n
    for i, b in enumerate(l):
        p = pos[b]
        fl[p] = i
        pos[b] = p + 1

    res = bytearray(n)
    row = primary
    for i in range(n):
        row = fl[row]
        res[i] = l[row]

    res.append(10)
    sys.stdout.buffer.write(res)


if __name__ == "__main__":
    main()
