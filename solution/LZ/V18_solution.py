from bisect import bisect_right
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    m = int(raw[0])
    starts = [0] * m
    srcs = [0] * m
    periods = [0] * m

    PREF_LIM = 4096
    prefix = bytearray()
    cur_len = 0
    idx = 1
    for i in range(m):
        starts[i] = cur_len
        if raw[idx] == b"L":
            ch = raw[idx + 1][0]
            srcs[i] = ch
            if cur_len < PREF_LIM:
                prefix.append(ch)
            cur_len += 1
            idx += 2
        else:
            src = int(raw[idx + 1])
            ln = int(raw[idx + 2])
            srcs[i] = src
            periods[i] = cur_len - src
            if cur_len < PREF_LIM:
                take = PREF_LIM - cur_len
                if ln < take:
                    take = ln
                for k in range(take):
                    prefix.append(prefix[src + k])
            cur_len += ln
            idx += 3

    q = int(raw[idx])
    queries = map(int, raw[idx + 1 : idx + 1 + q])
    out = bytearray(q + 1)

    if cur_len == m:
        # All phrases are literals: O(1) direct indexing!
        for qi, p in enumerate(queries):
            out[qi] = srcs[p]
        out[q] = 10
        sys.stdout.buffer.write(out)
        return

    plen = len(prefix)
    br = bisect_right
    for qi, p in enumerate(queries):
        while p >= plen:
            j = br(starts, p) - 1
            per = periods[j]
            if not per:
                out[qi] = srcs[j]
                break
            p = srcs[j] + (p - starts[j]) % per
        else:
            out[qi] = prefix[p]

    out[q] = 10
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    solve()
