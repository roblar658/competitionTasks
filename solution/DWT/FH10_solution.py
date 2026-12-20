import sys


def legall53_1d_fast(vec):
    m = len(vec)
    ms = (m + 1) >> 1
    md = m >> 1
    s = vec[0::2]
    d = vec[1::2]
    if ms == md:
        for i in range(md - 1):
            d[i] -= (s[i] + s[i + 1]) >> 1
        d[md - 1] -= s[ms - 1]
        s[0] += (d[0] + 1) >> 1
        for i in range(1, ms):
            s[i] += (d[i - 1] + d[i] + 2) >> 2
    else:
        for i in range(md):
            d[i] -= (s[i] + s[i + 1]) >> 1
        s[0] += (d[0] + 1) >> 1
        for i in range(1, md):
            s[i] += (d[i - 1] + d[i] + 2) >> 2
        s[md] += (d[md - 1] + 1) >> 1
    s.extend(d)
    return s


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    R = int(data[0])
    C = int(data[1])
    L = int(data[2])
    nums = list(map(int, data[3 : 3 + R * C]))
    mat = [nums[i * C : (i + 1) * C] for i in range(R)]

    r, c = R, C
    for _ in range(L):
        if c >= 2:
            for i in range(r):
                mat[i][:c] = legall53_1d_fast(mat[i][:c])
        if r >= 2:
            for j in range(c):
                col = [mat[i][j] for i in range(r)]
                tr = legall53_1d_fast(col)
                for i in range(r):
                    mat[i][j] = tr[i]
        r = (r + 1) >> 1
        c = (c + 1) >> 1

    sys.stdout.write("\n".join(" ".join(map(str, row)) for row in mat) + "\n")


if __name__ == "__main__":
    main()
