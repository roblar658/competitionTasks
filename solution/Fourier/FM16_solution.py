import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    p_min = int(data[1])
    p_max = int(data[2])
    x = list(map(int, data[3 : 3 + n]))

    # Signed Kronecker substitution in base B = 2^36 (9 hex digits)
    # R[d] = conv(rev(x), x)[n - 1 + d], |R[d]| <= 16384 * 10^6 < 2^34 < 2^35 = B / 2
    bias_in = 1024
    mask_in = int("000000400" * n, 16)
    p_int = int("".join(f"{v + bias_in:09x}" for v in x), 16) - mask_in
    q_int = int("".join(f"{v + bias_in:09x}" for v in reversed(x)), 16) - mask_in

    # Add 2^35 to every limb [0..2n-2], then slice ONLY [n-1+p_min .. n-1+p_max]
    cnt = p_max - p_min + 1
    prod = p_int * q_int + int("800000000" * (2 * n - 1), 16)
    low_shift = 36 * (n - 1 + p_min)
    window = (prod >> low_shift) & ((1 << (36 * cnt)) - 1)
    h = f"{window:0{cnt * 9}x}"

    # Unsigned 9-hex-digit chunks -> lexicographic max == numeric max!
    chunks = [h[i : i + 9] for i in range((cnt - 1) * 9, -1, -9)]
    best_hex = max(chunks)
    best_p = p_min + chunks.index(best_hex)
    best_v = int(best_hex, 16) - (1 << 35)
    sys.stdout.write(f"{best_p} {best_v}\n")


if __name__ == "__main__":
    main()
