import sys
from itertools import groupby

def solve():
    data = sys.stdin.read().split()
    mode = data[0]
    toks = data[2:]

    if mode == "ENC":
        cache = {}
        out = []
        extend = out.extend
        for is_zero, grp in groupby(toks, "0".__eq__):
            if is_zero:
                k = sum(1 for _ in grp)
                code = cache.get(k)
                if code is None:
                    m = k + 1
                    code = ["RUNB" if (m >> b) & 1 else "RUNA" for b in range(m.bit_length() - 1)]
                    cache[k] = code
                extend(code)
            else:
                extend(grp)
        sys.stdout.write(f"{len(out)}\n{' '.join(out)}\n")
    else:
        run_set = {"RUNA", "RUNB"}
        out = []
        extend = out.extend
        for is_run, grp in groupby(toks, run_set.__contains__):
            if is_run:
                zeros = 0
                w = 1
                for t in grp:
                    zeros += w if t == "RUNA" else (w << 1)
                    w <<= 1
                extend(["0"] * zeros)
            else:
                extend(grp)
        sys.stdout.write(f"{len(out)}\n{' '.join(out)}\n")

if __name__ == "__main__":
    solve()
