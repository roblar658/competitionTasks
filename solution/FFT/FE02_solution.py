import sys

def bitrev(a):
    n = len(a)
    if n <= 8:
        if n == 8:
            return [a[0], a[4], a[2], a[6], a[1], a[5], a[3], a[7]]
        if n == 4:
            return [a[0], a[2], a[1], a[3]]
        return a
    return bitrev(a[0::2]) + bitrev(a[1::2])

def main():
    data = sys.stdin.buffer.read().split()
    a = bitrev(data[1:])
    sys.stdout.buffer.write(b" ".join(a) + b"\n")

if __name__ == "__main__":
    main()
