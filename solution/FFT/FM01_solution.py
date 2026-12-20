import sys
from itertools import repeat
from operator import sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    m = int(data[1])
    a = list(map(int, data[2 : 2 + n]))
    b = list(map(int, data[2 + n : 2 + n + m]))

    # Signed Kronecker substitution in base B = 2^36 (9 hex digits)
    # |c_k| <= 16384 * 10^6 < 2^34 < 2^35 = B / 2
    bias_in = 1024
    mask_in = 0x400
    a_hex = "".join(f"{x + bias_in:09x}" for x in reversed(a))
    b_hex = "".join(f"{x + bias_in:09x}" for x in reversed(b))
    a_int = int(a_hex, 16) - int("000000400" * n, 16)
    b_int = int(b_hex, 16) - int("000000400" * m, 16)

    out_len = n + m - 1
    prod = a_int * b_int + int("800000000" * out_len, 16)
    h = f"{prod:0{out_len * 9}x}"
    half = 1 << 35
    res = [str(int(h[i : i + 9], 16) - half) for i in range((out_len - 1) * 9, -1, -9)]
    sys.stdout.write(" ".join(res) + "\n")


if __name__ == "__main__":
    main()
