import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    r = int(raw[0])
    CAP = 2_000_000_000_000_000_000
    left = [0] * (r + 1)
    right = [0] * (r + 1)
    lens = [0] * (r + 1)
    llen = [0] * (r + 1)

    idx = 1
    for i in range(1, r + 1):
        if raw[idx] == b"T":
            right[i] = raw[idx + 1][0]
            lens[i] = 1
            idx += 2
        else:
            a = int(raw[idx + 1])
            b = int(raw[idx + 2])
            idx += 3
            la = lens[a]
            left[i] = a
            right[i] = b
            llen[i] = la
            tot = la + lens[b]
            lens[i] = tot if tot < CAP else CAP

    q = int(raw[idx])
    queries = map(int, raw[idx + 1 : idx + 1 + q])
    out = bytearray(q + 1)

    for qi, p in enumerate(queries):
        cur = r
        ll = llen[cur]
        while ll:
            if p <= ll:
                cur = left[cur]
            else:
                p -= ll
                cur = right[cur]
            ll = llen[cur]
        out[qi] = right[cur]

    out[q] = 10
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    solve()
