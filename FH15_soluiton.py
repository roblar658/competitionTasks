import math
import sys


def fft(a: list[complex], invert: bool = False) -> None:
    n = len(a)

    # Bit-reversal permutation
    j = 0
    for i in range(1, n):
        bit = n >> 1
        while j & bit:
            j ^= bit
            bit >>= 1
        j ^= bit
        if i < j:
            a[i], a[j] = a[j], a[i]

    # Iterativ Cooley-Tukey FFT
    length = 2
    while length <= n:
        half = length >> 1
        ang = (2.0 * math.pi / length) * (1 if invert else -1)
        twiddles = [
            complex(math.cos(ang * k), math.sin(ang * k))
            for k in range(half)
        ]
        for i in range(0, n, length):
            for k in range(half):
                u = a[i + k]
                v = a[i + k + half] * twiddles[k]
                a[i + k] = u + v
                a[i + k + half] = u - v
        length <<= 1

    if invert:
        for i in range(n):
            a[i] /= n


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    n = int(data[0])
    q_min = int(data[1])
    q_max = int(data[2])

    # 1. Beregn X = FFT(x)
    x = [complex(int(v), 0.0) for v in data[3 : 3 + n]]
    fft(x, invert=False)

    # 2. Beregn log-effektspektret L[k] = ln(|X[k]|^2 + 1.0)
    log_power = [
        complex(math.log(z.real * z.real + z.imag * z.imag + 1.0), 0.0)
        for z in x
    ]

    # 3. Beregn det reelle effekt-cepstrum c[q] = Re(IFFT(L)[q])
    fft(log_power, invert=True)

    # 4. Find tau* i [Q_min, Q_max] der maksimerer c[q]
    tau_star = max(range(q_min, q_max + 1), key=lambda q: log_power[q].real)
    print(tau_star)


if __name__ == "__main__":
    solve()
