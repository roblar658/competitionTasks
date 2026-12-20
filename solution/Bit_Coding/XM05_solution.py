import sys
from bisect import bisect_right

def solve():
    data = sys.stdin.read().split()
    fib = [1, 2]
    while fib[-1] <= 1_000_000_000_000:
        fib.append(fib[-1] + fib[-2])

    mode = data[0]
    if mode == "ENC":
        cache = {}
        out = []
        append = out.append
        br = bisect_right
        for tok in data[2:]:
            res = cache.get(tok)
            if res is None:
                x = int(tok)
                m = br(fib, x) - 1
                x -= fib[m]
                mask = 1
                j = m - 1
                while x:
                    j = br(fib, x, 0, j) - 1
                    x -= fib[j]
                    mask |= 1 << (m - j)
                    j -= 1
                res = f"{mask:0{m + 1}b}1"
                cache[tok] = res
            append(res)
        sys.stdout.write("".join(out) + "\n")
    else:
        bits = data[1]
        parts = bits.split("11")
        parts.pop()
        cache = {}
        out = []
        append = out.append
        for u in parts:
            res = cache.get(u)
            if res is None:
                val = fib[len(u)]
                pos = u.find("1")
                while pos != -1:
                    val += fib[pos]
                    pos = u.find("1", pos + 2)
                res = str(val)
                cache[u] = res
            append(res)
        sys.stdout.write(f"{len(out)}\n{' '.join(out)}\n")

if __name__ == "__main__":
    solve()
