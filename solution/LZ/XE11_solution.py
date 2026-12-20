import sys


def solve() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return
    w = int(raw[0])
    s = raw[2]
    n = len(s)
    rfind = s.rfind

    out = []
    append = out.append
    for p in map(int, raw[3:]):
        if p == 0:
            append("0 0")
            continue
        lo = p - w if p > w else 0
        j = rfind(s[p:p + 1], lo, p)
        if j == -1:
            append("0 0")
            continue
        max_l = n - p
        best_l = 0
        best_j = -1
        while j != -1:
            l = best_l + 1
            if s[j + l:j + max_l] == s[p + l:n]:
                best_l = max_l
                best_j = j
                break
            while l + 32 <= max_l and s[j + l:j + l + 32] == s[p + l:p + l + 32]:
                l += 32
            while l < max_l and s[j + l] == s[p + l]:
                l += 1
            best_l = l
            best_j = j
            if best_l == max_l or j == lo:
                break
            j = rfind(s[p:p + best_l + 1], lo, j + best_l)
        append(f"{p - best_j} {best_l}")

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
