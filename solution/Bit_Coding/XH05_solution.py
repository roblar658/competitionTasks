from bisect import bisect_left
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    q = int(data[1])
    raw_a = data[2 : 2 + n]
    a = list(map(int, raw_a))

    u_max = a[-1]
    q_div = u_max // n
    L = 0 if q_div == 0 else q_div.bit_length() - 1
    total_bits = n * L + n + (u_max >> L) + 1

    # Keep raw bytes for zero-conversion output!
    out = [f"{L} {total_bits}".encode()]
    out_append = out.append
    bl = bisect_left
    neg1 = b"-1"

    cmds = data[2 + n :: 2]
    args = data[3 + n :: 2]

    for cmd, arg_b in zip(cmds, args):
        v = int(arg_b)
        if cmd[0] == 65:  # 'A' -> ACC
            out_append(raw_a[v])
        else:  # 'G' -> GEQ
            if v > u_max:
                out_append(neg1)
            else:
                out_append(raw_a[bl(a, v)])

    sys.stdout.buffer.write(b"\n".join(out) + b"\n")


if __name__ == "__main__":
    solve()
