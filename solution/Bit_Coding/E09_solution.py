import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    n = len(s)
    find = s.find
    out: list[str] = []
    append = out.append
    extend = out.extend
    i = 0
    while i < n:
        if s[i] == 49:
            j = find(48, i + 1)
            if j == -1:
                extend(["1"] * (n - i))
                break
            extend(["1"] * (j - i))
            i = j
        else:
            j = find(49, i + 1)
            end = j + j - i + 1
            append(str(int(s[j:end], 2)))
            i = end
    sys.stdout.buffer.write((" ".join(out) + "\n").encode("ascii"))


if __name__ == "__main__":
    main()
