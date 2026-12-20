import sys
from math import log2


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    n = len(s)
    s_count = s.count
    sum_c_logc = 0.0
    for b in range(33, 127):
        c = s_count(b)
        if c:
            sum_c_logc += c * log2(c)
    total = n * log2(n) - sum_c_logc
    if abs(total) < 1e-12:
        total = 0.0
    h = total / n
    sys.stdout.write(f"{h:.4f} {total:.4f}\n")


if __name__ == "__main__":
    main()
