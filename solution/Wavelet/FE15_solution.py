import sys
from itertools import repeat
from operator import add, rshift, sub

def main():
    data = sys.stdin.buffer.read().split()
    r = int(data[0])
    c = int(data[1])
    vals = list(map(int, data[2:]))
    hr = r >> 1
    top = [None] * hr
    bot = [None] * hr
    ones = repeat(1)
    idx = 0
    for i in range(hr):
        r0 = vals[idx:idx + c]
        idx += c
        r1 = vals[idx:idx + c]
        idx += c
        e0 = r0[0::2]
        o0 = r0[1::2]
        t0 = list(map(rshift, map(add, e0, o0), ones)) + list(map(sub, e0, o0))
        e1 = r1[0::2]
        o1 = r1[1::2]
        t1 = list(map(rshift, map(add, e1, o1), ones)) + list(map(sub, e1, o1))
        top[i] = " ".join(map(str, map(rshift, map(add, t0, t1), ones)))
        bot[i] = " ".join(map(str, map(sub, t0, t1)))
    sys.stdout.write("\n".join(top + bot) + "\n")

if __name__ == "__main__":
    main()
