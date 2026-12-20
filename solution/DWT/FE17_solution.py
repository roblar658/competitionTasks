import sys

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    t = int(data[1])
    nt = -t
    zt = [nt < v < t for v in map(int, data[2:])]
    zt[0] = False
    for i in range((n >> 1) - 1, 0, -1):
        if zt[i]:
            zt[i] = zt[i << 1] and zt[(i << 1) | 1]
    roots = [str(i) for i in range(1, n) if zt[i] and not zt[i >> 1]]
    if not roots:
        sys.stdout.write("0\nNONE\n")
    else:
        sys.stdout.write(f"{len(roots)}\n" + " ".join(roots) + "\n")

if __name__ == "__main__":
    main()
