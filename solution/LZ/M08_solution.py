import sys


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    w = int(tokens[0])
    l = int(tokens[1])
    s = tokens[2]
    n = len(s)
    rfind = s.rfind
    chars = [chr(i) for i in range(128)]

    pos = 0
    out = []
    out_append = out.append

    while pos < n:
        win_start = pos - w if pos > w else 0
        rem = n - pos
        max_len = l if l < rem else rem

        best_len = 0
        best_start = pos
        while best_len < max_len and best_start > win_start:
            nxt_len = best_len + 1
            idx = rfind(s[pos : pos + nxt_len], win_start, best_start + best_len)
            if idx == -1:
                break
            best_start = idx
            best_len = nxt_len
            while best_len < max_len and s[best_start + best_len] == s[pos + best_len]:
                best_len += 1

        if best_len == 0:
            out_append(f"0 0 {chars[s[pos]]}")
            pos += 1
        elif pos + best_len < n:
            out_append(f"{pos - best_start} {best_len} {chars[s[pos + best_len]]}")
            pos += best_len + 1
        else:
            out_append(f"{pos - best_start} {best_len} -")
            pos += best_len

    sys.stdout.write(f"{len(out)}\n" + "\n".join(out) + "\n")


if __name__ == "__main__":
    main()
