import sys
from itertools import groupby


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    data = bytes(map(int, it))

    out = bytearray()
    out_append = out.append
    out_extend = out.extend
    lits = bytearray()
    lits_append = lits.append
    lits_clear = lits.clear

    for v, grp in groupby(data):
        run = len(list(grp))
        if run >= 3:
            if lits:
                out_append(len(lits) - 1)
                out_extend(lits)
                lits_clear()
            rem = run
            while rem >= 128:
                out_append(129)
                out_append(v)
                rem -= 128
            if rem >= 3:
                out_append(257 - rem)
                out_append(v)
            elif rem == 2:
                lits_append(v)
                lits_append(v)
            elif rem == 1:
                lits_append(v)
        else:
            for _ in range(run):
                lits_append(v)
                if len(lits) == 128:
                    out_append(127)
                    out_extend(lits)
                    lits_clear()

    if lits:
        out_append(len(lits) - 1)
        out_extend(lits)

    str_lut = [str(x) for x in range(256)]
    sys.stdout.write(f"{len(out)}\n" + " ".join(map(str_lut.__getitem__, out)) + "\n")


if __name__ == "__main__":
    main()
