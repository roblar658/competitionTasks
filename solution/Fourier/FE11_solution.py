import sys

def main():
    data = list(map(int, sys.stdin.buffer.read().split()))
    n = data[0]
    half = (n >> 1) + 1
    res = data[1:1 + 2 * half:2]
    ims = data[2:1 + 2 * half:2]
    out = [f"{r} {i}" for r, i in zip(res, ims)]
    end = n - half
    out.extend(f"{res[k]} {-ims[k]}" for k in range(end, 0, -1))
    sys.stdout.write("\n".join(out) + "\n")

if __name__ == "__main__":
    main()
