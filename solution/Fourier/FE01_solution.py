import sys
from collections import Counter

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    cnt = Counter(data[1:])
    s = 0
    e = 0
    for tok, c in cnt.items():
        v = int(tok)
        vc = v * c
        s += vc
        e += v * vc
    sys.stdout.write(f"{s} {e} {n * e - s * s}\n")

if __name__ == "__main__":
    main()
