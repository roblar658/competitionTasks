import sys

def main():
    it = map(int, sys.stdin.buffer.read().split())
    next(it)
    lut = [1 if s <= 2 else 1 << (s - 2).bit_length() for s in range(2049)]
    out = []
    append = out.append
    for a, b in zip(it, it):
        s = a + b
        n = lut[s] if s <= 2048 else 1 << (s - 2).bit_length()
        append(f"{n} {(n << 1) - s}")
    sys.stdout.write("\n".join(out) + "\n")

if __name__ == "__main__":
    main()
