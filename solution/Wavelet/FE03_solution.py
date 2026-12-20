import sys

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    x = list(map(int, data[1:]))
    s = [(x[i] + x[i + 1]) >> 1 for i in range(0, n, 2)]
    d = [x[i] - x[i + 1] for i in range(0, n, 2)]
    sys.stdout.write(" ".join(map(str, s)) + "\n" + " ".join(map(str, d)) + "\n")

if __name__ == "__main__":
    main()
