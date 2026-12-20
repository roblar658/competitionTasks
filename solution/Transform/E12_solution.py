import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    alpha = bytearray(b"abcdefghijklmnopqrstuvwxyz")
    s26 = tuple(map(str, range(26)))
    find = alpha.find
    pop = alpha.pop
    insert = alpha.insert
    front = 97
    out: list[str] = []
    append = out.append
    for c in s:
        if c == front:
            append("0")
        else:
            pos = find(c)
            append(s26[pos])
            pop(pos)
            insert(0, c)
            front = c
    sys.stdout.buffer.write((" ".join(out) + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
