import sys
import numpy as np


def main() -> None:
    data = np.fromstring(sys.stdin.read(), dtype=np.float64, sep=" ")
    if data.size == 0:
        return

    n = int(data[0])
    x = data[1 : n + 1]
    half_n = n >> 1
    m = 1 << (n + half_n - 1).bit_length()

    k = np.arange(n, dtype=np.int64)
    chirp = np.exp((1j * np.pi / n) * ((k * k) % (2 * n)))

    a = np.zeros(m, dtype=np.complex128)
    a[:n] = x * chirp.conj()

    b = np.zeros(m, dtype=np.complex128)
    b[: half_n + 1] = chirp[: half_n + 1]
    b[m - n + 1 :] = chirp[n - 1 : 0 : -1]

    c = np.fft.ifft(np.fft.fft(a) * np.fft.fft(b))[1 : half_n + 1]
    r = c.real
    im = c.imag
    idx = int(np.argmax(r * r + im * im))
    best_k = idx + 1
    best_mag = float(np.abs(c[idx]))

    print(f"{best_k} {round(best_mag)}")


if __name__ == "__main__":
    main()
