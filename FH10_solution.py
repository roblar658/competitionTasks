import sys


def legall_53_1d(a: list[int]) -> list[int]:
    m = len(a)
    m_s = (m + 1) // 2
    m_d = m // 2

    s = [a[2 * i] for i in range(m_s)]
    d = [a[2 * i + 1] for i in range(m_d)]

    # Predict-trin
    for i in range(m_d):
        s_right = s[i + 1] if i + 1 < m_s else s[m_s - 1]
        d[i] -= (s[i] + s_right) // 2

    # Update-trin
    for i in range(m_s):
        d_left = d[i - 1] if i > 0 else d[0]
        d_right = d[i] if i < m_d else d[m_d - 1]
        s[i] += (d_left + d_right + 2) // 4

    return s + d


def dwt_2d_legall_53(matrix: list[list[int]], levels: int) -> list[list[int]]:
    r = len(matrix)
    c = len(matrix[0])

    for _ in range(levels):
        # 1. Anvend 1D DWT på de r aktive rækker
        if c >= 2:
            for i in range(r):
                matrix[i][:c] = legall_53_1d(matrix[i][:c])

        # 2. Anvend 1D DWT på de c aktive kolonner
        if r >= 2:
            for j in range(c):
                col = [matrix[i][j] for i in range(r)]
                transformed = legall_53_1d(col)
                for i in range(r):
                    matrix[i][j] = transformed[i]

        # 3. Opdater aktiv delmatrix
        r = (r + 1) // 2
        c = (c + 1) // 2

    return matrix


def main() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    R, C, L = map(int, data[:3])
    nums = list(map(int, data[3:]))
    matrix = [nums[i * C : (i + 1) * C] for i in range(R)]

    result = dwt_2d_legall_53(matrix, L)

    out = "\n".join(" ".join(map(str, row)) for row in result)
    print(out)


if __name__ == "__main__":
    main()
