import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    n = int(next(it))
    freqs = list(map(int, it))
    if n == 1:
        sys.stdout.write(f"{freqs[0]}\n")
        return
    freqs.sort()
    inf = 1 << 120
    freqs.append(inf)
    merged = []
    m_append = merged.append
    i = 0
    j = 0
    mlen = 0
    total = 0
    for _ in range(n - 1):
        fi = freqs[i]
        if j < mlen and merged[j] < fi:
            a = merged[j]
            j += 1
        else:
            a = fi
            i += 1
        fi = freqs[i]
        if j < mlen and merged[j] < fi:
            b = merged[j]
            j += 1
        else:
            b = fi
            i += 1
        s = a + b
        total += s
        m_append(s)
        mlen += 1
    sys.stdout.write(f"{total}\n")


if __name__ == "__main__":
    main()
