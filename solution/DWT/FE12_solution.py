import sys
from itertools import islice

def main():
    it = map(int, sys.stdin.buffer.read().split())
    n = next(it)
    levels = next(it)
    a_len = n >> levels
    energies = [sum(v * v for v in islice(it, a_len))]
    size = a_len
    for _ in range(levels):
        energies.append(sum(v * v for v in islice(it, size)))
        size <<= 1
    best = energies.index(max(energies))
    name = f"A{levels}" if best == 0 else f"D{levels - best + 1}"
    sys.stdout.write(" ".join(map(str, energies)) + f"\n{name}\n")

if __name__ == "__main__":
    main()
