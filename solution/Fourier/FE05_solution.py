import sys

def main():
    data = sys.stdin.buffer.read().split()
    fs = int(data[0])
    half = fs >> 1
    out = [str(fs - r if (r := int(tok) % fs) > half else r) for tok in data[2:]]
    sys.stdout.write(" ".join(out) + "\n")

if __name__ == "__main__":
    main()
