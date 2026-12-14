import sys

_TRANS = bytes.maketrans(b"OZ", b"10")
_SMALL = tuple((f" {i} ".encode(), b"O" * i + b"Z") for i in range(16))


class UnaryCache(dict):
    def __missing__(self, tok):
        val = b"1" * int(tok) + b"0"
        self[tok] = val
        return val


def solve():
    _, sep, line = sys.stdin.buffer.read().partition(b"\n")
    if not sep:
        return
    line = line.strip()
    if not line:
        return

    s = (b" " + line + b" ").replace(b" ", b"  ")
    for pat, rep in _SMALL:
        s = s.replace(pat, rep)
        if s.find(b" ", 1) == len(s) - 1:
            out = s.translate(_TRANS, b" ")
            break
    else:
        cache = UnaryCache()
        out = b"".join(
            [t if t[0] > 57 else cache[t] for t in s.split()]
        ).translate(_TRANS)

    write = sys.stdout.buffer.write
    write(out)
    write(b"\n")


if __name__ == "__main__":
    solve()
