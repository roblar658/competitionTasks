import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    gamma = [""] + ["0" * (l.bit_length() - 1) + f"{l:b}" for l in range(1, 65)]
    small = [""] + [gamma[x.bit_length()] + f"{x:b}"[1:] for x in range(1, 2048)]
    out = []
    append = out.append
    for x in map(int, it):
        if x < 2048:
            append(small[x])
        else:
            b = bin(x)
            append(gamma[len(b) - 2])
            append(b[3:])
    sys.stdout.write("".join(out) + "\n")


if __name__ == "__main__":
    main()
