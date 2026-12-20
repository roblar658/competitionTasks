import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    a = list(map(int, data[2 : 2 + n]))

    lens = []
    m = n
    for _ in range(levels):
        if m < 2:
            break
        lens.append(m)
        m = (m + 1) >> 1

    s = a[:m]
    for ln in reversed(lens):
        e = (ln + 1) >> 1
        d = a[e:ln]
        if ln & 1:
            dl = [d[0]] + d
            dr = d + [d[-1]]
            s = [si - ((x + y + 2) >> 2) for si, x, y in zip(s, dl, dr)]
            d = [di + ((sl + sr) >> 1) for di, sl, sr in zip(d, s, s[1:])]
        else:
            dl = [d[0]] + d[:-1]
            dr = d
            s = [si - ((x + y + 2) >> 2) for si, x, y in zip(s, dl, dr)]
            d = [di + ((sl + sr) >> 1) for di, sl, sr in zip(d, s, s[1:] + [s[-1]])]
        out = [0] * ln
        out[0::2] = s
        out[1::2] = d
        s = out

    sys.stdout.write(" ".join(map(str, s)) + "\n")


if __name__ == "__main__":
    main()
