import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    counts = [0] * 676
    prev = s[0] - 65
    for b in s[1:]:
        cur = b - 65
        counts[prev * 26 + cur] += 1
        prev = cur
    best_c = max(counts)
    best_idx = counts.index(best_c)
    a, b = divmod(best_idx, 26)
    sys.stdout.write(f"{chr(65 + a)}{chr(65 + b)} {best_c}\n")


if __name__ == "__main__":
    main()
