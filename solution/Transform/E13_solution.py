import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    alpha = bytearray(b"abcdefghijklmnopqrstuvwxyz")
    pop = alpha.pop
    insert = alpha.insert
    front = 97
    out = bytearray()
    append = out.append
    for p in map(int, it):
        if p:
            front = pop(p)
            insert(0, front)
        append(front)
    out.append(10)
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    main()
