import sys
import numpy as np


def solve() -> None:
    arr = np.fromstring(sys.stdin.read(), dtype=np.float64, sep=" ")
    if arr.size == 0:
        return

    n = int(arr[0])
    q_min = int(arr[1])
    q_max = int(arr[2])

    # 1. Beregn den ikke-negative halvdel af FFT(x) (længde N/2 + 1)
    X = np.fft.rfft(arr[3 : 3 + n])

    # 2. Beregn log-effektspektret L[k] = ln(|X[k]|^2 + 1.0)
    L = np.log(X.real * X.real + X.imag * X.imag + 1.0)

    # 3. Beregn det reelle effekt-cepstrum c[q] = Re(IFFT(L)[q])
    c = np.fft.irfft(L, n=n)

    # 4. Find tau* i [Q_min, Q_max] der maksimerer c[q]
    tau_star = q_min + int(np.argmax(c[q_min : q_max + 1]))
    print(tau_star)


if __name__ == "__main__":
    solve()
