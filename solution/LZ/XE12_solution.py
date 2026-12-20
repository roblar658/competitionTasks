from itertools import batched
import sys


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    if not lines:
        return
    n = int(lines[0])
    byte_str = [str(i) for i in range(256)]
    out_flags = []
    append = out_flags.append
    num_m = 0
    for grp in batched(lines[1:n + 1], 8):
        val = 0
        bit = 1
        for ln in grp:
            if ln[0] == 77:
                val |= bit
                num_m += 1
            bit <<= 1
        append(byte_str[val])
    total = len(out_flags) + n + num_m
    sys.stdout.write(f"{total}\n" + " ".join(out_flags) + "\n")


if __name__ == "__main__":
    solve()
