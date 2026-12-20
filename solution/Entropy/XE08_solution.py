import sys


def solve() -> None:
    s = sys.stdin.read().strip()
    if not s:
        return
    n = len(s)
    n1 = n - 1
    total_cost = 0
    rows = []
    count = s.count
    for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ":
        f = count(ch)
        if f:
            bits = (n1 // f).bit_length()
            total_cost += f * bits
            rows.append(f"{ch} {f} {bits}")
    sys.stdout.write(f"{total_cost} {len(rows)}\n" + "\n".join(rows) + "\n")


if __name__ == "__main__":
    solve()
