from itertools import islice
import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    words = raw[1:]
    words.sort()
    for a, b in zip(words, islice(words, 1, None)):
        if b.startswith(a):
            sys.stdout.buffer.write(b"INVALID " + a + b" " + b + b"\n")
            return
    lens = list(map(len, words))
    sys.stdout.write(f"VALID {min(lens)} {max(lens)}\n")


if __name__ == "__main__":
    solve()
