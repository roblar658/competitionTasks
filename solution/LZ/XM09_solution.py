import sys

def solve():
    data = sys.stdin.read().split()
    b_len = int(data[0])
    block = list(map(int, data[1:1 + b_len]))

    out = bytearray()
    extend = out.extend
    pos = 0

    while pos < b_len:
        tok = block[pos]
        pos += 1
        lit_len = tok >> 4
        match_base = tok & 15

        if lit_len == 15:
            while True:
                ext = block[pos]
                pos += 1
                lit_len += ext
                if ext < 255:
                    break

        if lit_len:
            extend(block[pos:pos + lit_len])
            pos += lit_len

        if pos == b_len:
            break

        offset = block[pos] | (block[pos + 1] << 8)
        pos += 2

        match_len = match_base + 4
        if match_base == 15:
            while True:
                ext = block[pos]
                pos += 1
                match_len += ext
                if ext < 255:
                    break

        if offset == 1:
            extend(bytes((out[-1],)) * match_len)
        elif offset >= match_len:
            start = len(out) - offset
            extend(out[start:start + match_len])
        else:
            q, r = divmod(match_len, offset)
            pat = bytes(out[-offset:])
            extend(pat * q)
            if r:
                extend(pat[:r])

    sys.stdout.write(out.decode("ascii") + "\n")

if __name__ == "__main__":
    solve()
