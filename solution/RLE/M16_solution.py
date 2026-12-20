import sys


def main() -> None:
    lines = sys.stdin.buffer.read().split()
    l1, l2 = lines[0], lines[1]
    to_space = bytes(b if 48 <= b <= 57 else 32 for b in range(256))
    digits = b"0123456789"

    cnt1 = list(map(int, l1.translate(to_space).split()))
    chr1 = l1.translate(None, digits)
    cnt2 = list(map(int, l2.translate(to_space).split()))
    chr2 = l2.translate(None, digits)

    n1 = len(cnt1)
    n2 = len(cnt2)
    i = j = 0
    c1, ch1 = cnt1[0], chr1[0]
    c2, ch2 = cnt2[0], chr2[0]
    diff = 0

    while True:
        if c1 < c2:
            if ch1 != ch2:
                diff += c1
            c2 -= c1
            i += 1
            if i == n1:
                break
            c1, ch1 = cnt1[i], chr1[i]
        elif c2 < c1:
            if ch1 != ch2:
                diff += c2
            c1 -= c2
            j += 1
            if j == n2:
                break
            c2, ch2 = cnt2[j], chr2[j]
        else:
            if ch1 != ch2:
                diff += c1
            i += 1
            j += 1
            if i == n1 or j == n2:
                break
            c1, ch1 = cnt1[i], chr1[i]
            c2, ch2 = cnt2[j], chr2[j]

    sys.stdout.write(f"{diff}\n")


if __name__ == "__main__":
    main()
