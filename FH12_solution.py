import sys


def inverse_1d_legall_53(vec: list[int]) -> list[int]:
    m = len(vec)
    m_s = (m + 1) // 2
    m_d = m // 2

    s = vec[:m_s]
    d = vec[m_s:]

    # 1. Fortryd update-trinnet
    for i in range(m_s):
        d_left = d[max(i - 1, 0)]
        d_right = d[min(i, m_d - 1)]
        s[i] -= (d_left + d_right + 2) // 4

    # 2. Fortryd predict-trinnet
    for i in range(m_d):
        d[i] += (s[i] + s[min(i + 1, m_s - 1)]) // 2

    # 3. Flet (interleave) tilbage til én vektor
    a = [0] * m
    for i in range(m_s):
        a[2 * i] = s[i]
    for i in range(m_d):
        a[2 * i + 1] = d[i]

    return a


def main() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    it = iter(data)
    R = int(next(it))
    C = int(next(it))
    L = int(next(it))

    mat = [[int(next(it)) for _ in range(C)] for _ in range(R)]

    # Forudberegn aktive dimensioner (r_l, c_l) for l = 0..L-1
    dims = [(R, C)]
    for _ in range(L - 1):
        r_prev, c_prev = dims[-1]
        dims.append(((r_prev + 1) // 2, (c_prev + 1) // 2))

    # Iterér baglæns fra l = L - 1 ned til 0
    for r, c in reversed(dims):
        # 1. Kolonner (rækker 0..r-1)
        if r >= 2:
            for j in range(c):
                col = [mat[i][j] for i in range(r)]
                reconstructed = inverse_1d_legall_53(col)
                for i in range(r):
                    mat[i][j] = reconstructed[i]

        # 2. Rækker (kolonner 0..c-1)
        if c >= 2:
            for i in range(r):
                mat[i][:c] = inverse_1d_legall_53(mat[i][:c])

    out = "\n".join(" ".join(map(str, row)) for row in mat)
    sys.stdout.write(out + "\n")


if __name__ == "__main__":
    main()
