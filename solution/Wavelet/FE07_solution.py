import sys
from itertools import chain

def main():
    it = map(int, sys.stdin.buffer.read().split())
    n = next(it)
    levels = next(it)
    bands = [[] for _ in range(levels + 1)]
    pending = [None] * levels
    appends = [b.append for b in bands]
    for v in it:
        lvl = 0
        while lvl < levels:
            prev = pending[lvl]
            if prev is None:
                pending[lvl] = v
                break
            pending[lvl] = None
            appends[levels - lvl](prev - v)
            v = (prev + v) >> 1
            lvl += 1
        else:
            appends[0](v)
    sys.stdout.write(" ".join(map(str, chain.from_iterable(bands))) + "\n")

if __name__ == "__main__":
    main()
