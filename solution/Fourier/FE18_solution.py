import sys
from math import cos, gcd, pi

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    k = int(data[1])
    if k == 0:
        s = sum(map(int, data[2:]))
        sys.stdout.write(f"{s * s}\n")
        return
    g = gcd(n, k)
    m = n // g
    km = k // g
    if m == 2:
        x = list(map(int, data[2:]))
        s = sum(x[0::2]) - sum(x[1::2])
        sys.stdout.write(f"{s * s}\n")
        return
    if m == 4:
        x = list(map(int, data[2:]))
        re = sum(x[0::4]) - sum(x[2::4])
        im = sum(x[1::4]) - sum(x[3::4])
        sys.stdout.write(f"{re * re + im * im}\n")
        return
    if g > 1:
        x = list(map(int, data[2:]))
        seq = [float(sum(x[j::m])) for j in range(m)]
    else:
        seq = map(float, data[2:])
    c = 2.0 * cos(2.0 * pi * km / m)
    s1 = 0.0
    s2 = 0.0
    for v in seq:
        s1, s2 = v + c * s1 - s2, s1
    p = s1 * s1 + s2 * s2 - c * s1 * s2
    sys.stdout.write(f"{0 if p < 0.0 else round(p)}\n")

if __name__ == "__main__":
    main()
