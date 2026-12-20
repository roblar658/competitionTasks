import sys
from itertools import repeat
from operator import add


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    x = list(map(int, data[1 : 1 + n]))
    y = list(map(int, data[1 + n : 1 + 2 * n]))

    # Signed Kronecker substitution in base B = 2^36 (9 hex digits)
    # Fold circular correlation directly in big-int before hex extraction!
    bias_in = 1024
    mask_in = int("000000400" * n, 16)
    p_int = int("".join(f"{v + bias_in:09x}" for v in x), 16) - mask_in
    q_int = int("".join(f"{v + bias_in:09x}" for v in reversed(y)), 16) - mask_in

    # p_int has x[n-1-i] at B^i; q_int has y[j] at B^j
    # Add H = 2^34 (0x400000000) to every limb of product (2n - 1 limbs)
    prod = p_int * q_int + int("400000000" * (2 * n - 1), 16)
    shift = 36 * (n - 1)
    hi = prod >> shift
    lo = prod - (hi << shift)

    # folded limb d = C[d] + 2^35, strictly in (2^34, 3*2^34) subset (0, 2^36)
    folded = hi + (lo << 36) + (1 << 34)
    h = f"{folded:0{n * 9}x}"

    # Since every 9-hex-digit chunk is unsigned in [0, 2^36), lexicographic max == numeric max!
    chunks = [h[i : i + 9] for i in range((n - 1) * 9, -1, -9)]
    best_hex = max(chunks)
    best_d = chunks.index(best_hex)
    best_v = int(best_hex, 16) - (1 << 35)
    sys.stdout.write(f"{best_d} {best_v}\n")


if __name__ == "__main__":
    main()
