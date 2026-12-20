import sys
from itertools import chain, repeat
from operator import add, rshift, sub

def main():
    data = sys.stdin.buffer.read().split()
    m = int(data[0])
    s = list(map(int, data[1:m + 1]))
    d = list(map(int, data[m + 1:]))
    b = list(map(sub, s, map(rshift, d, repeat(1))))
    a = map(add, b, d)
    sys.stdout.write(" ".join(map(str, chain.from_iterable(zip(a, b)))) + "\n")

if __name__ == "__main__":
    main()
