import sys


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    k = int(tokens[0])
    c0 = [0]
    c1 = [0]

    for i in range(k):
        sym = tokens[2 * i + 1][0]
        code = tokens[2 * i + 2]
        u = 0
        last = len(code) - 1
        for j, b in enumerate(code):
            if j == last:
                if b == 48:
                    c0[u] = -sym
                else:
                    c1[u] = -sym
            else:
                if b == 48:
                    nxt = c0[u]
                    if nxt == 0:
                        nxt = len(c0)
                        c0[u] = nxt
                        c0.append(0)
                        c1.append(0)
                else:
                    nxt = c1[u]
                    if nxt == 0:
                        nxt = len(c0)
                        c1[u] = nxt
                        c0.append(0)
                        c1.append(0)
                u = nxt

    bits = tokens[2 * k + 1]
    n = len(bits)
    cache = [{} for _ in range(len(c0))]
    out_parts = []
    append_part = out_parts.append
    u = 0
    limit = n - (n & 7)
    for i in range(0, limit, 8):
        chunk = bits[i : i + 8]
        cu = cache[u]
        res = cu.get(chunk)
        if res is None:
            nu = u
            buf = bytearray()
            for b in chunk:
                nu = c0[nu] if b == 48 else c1[nu]
                if nu < 0:
                    buf.append(-nu)
                    nu = 0
            res = (nu, bytes(buf))
            cu[chunk] = res
        u, seg = res
        append_part(seg)

    if limit < n:
        rem = bytearray()
        for b in bits[limit:]:
            u = c0[u] if b == 48 else c1[u]
            if u < 0:
                rem.append(-u)
                u = 0
        append_part(bytes(rem))

    append_part(b"\n")
    sys.stdout.buffer.write(b"".join(out_parts))


if __name__ == "__main__":
    main()
