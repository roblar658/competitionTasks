import sys
from operator import mul

def main():
    data = sys.stdin.buffer.read().split()
    d = int(data[1])
    x = list(map(int, data[2:]))
    y = x[-d:] + x[:-d] if d else x
    rd = sum(map(mul, x, y))
    sys.stdout.write(f"{rd}\n" + " ".join(map(str, y)) + "\n")

if __name__ == "__main__":
    main()
