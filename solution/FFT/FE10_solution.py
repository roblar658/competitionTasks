import sys

def main():
    n, s, m = map(int, sys.stdin.buffer.read().split())
    h = 1 << (s - 1)
    g = n >> s
    mask = h - 1
    hi = ~mask
    lines = [f"{g} {h}"]
    lines.extend(
        f"{(i := ((t & hi) << 1) | (t & mask))} {i + h}"
        for t in range(m)
    )
    sys.stdout.write("\n".join(lines) + "\n")

if __name__ == "__main__":
    main()
