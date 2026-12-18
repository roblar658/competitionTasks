from itertools import repeat
import math
from operator import add, mul, sub
import sys


def stockham_fft(a, w_table):
  n = len(a)
  b = [0j] * n
  half_n = n >> 1
  l = 1
  m = half_n

  while l < n:
    step = m << 1
    if l <= m:
      # k = 0 har rotasjonsfaktor 1 (ingen multiplikasjon)
      u = a[:m]
      v = a[m:step]
      b[:m] = map(add, u, v)
      b[half_n : half_n + m] = map(sub, u, v)

      for k in range(1, l):
        base = k * step
        u = a[base : base + m]
        v = list(map(mul, a[base + m : base + step], repeat(w_table[k * m])))
        dst = k * m
        b[dst : dst + m] = map(add, u, v)
        b[dst + half_n : dst + half_n + m] = map(sub, u, v)
    else:
      twiddles = w_table if m == 1 else w_table[::m]
      for j in range(m):
        u = a[j::step]
        v = list(map(mul, a[j + m :: step], twiddles))
        b[j:half_n:m] = map(add, u, v)
        b[half_n + j :: m] = map(sub, u, v)

    a, b = b, a
    l <<= 1
    m >>= 1

  return a


def solve():
  nums = list(map(int, sys.stdin.buffer.read().split()))
  if not nums:
    return

  n = nums[0]
  m = n >> 1
  q = n >> 2

  # Kvartbølge-beregning av rotasjonsfaktorer e^(-2*pi*i*k/N)
  w_fwd = [0j] * m
  ang_step = -2.0 * math.pi / n
  cos = math.cos
  sin = math.sin
  for k in range(q):
    ang = ang_step * k
    c = cos(ang)
    s = sin(ang)
    w_fwd[k] = complex(c, s)
    w_fwd[k + q] = complex(s, -c)

  # 1. Pakk begge reelle signalene y og h inn i én kompleks FFT av lengde N
  z = list(map(complex, nums[1 : 1 + n], nums[1 + n : 1 + 2 * n]))
  Z = stockham_fft(z, w_fwd)

  # 2. Beregn X[k] = Y[k] / H[k] kun for k = 0..N/2 ved konjugert symmetri
  X = [Z[0].real / Z[0].imag]
  X.extend(
      1j * (a + b) / (a - b)
      for a, b in zip(Z[1:m], (v.conjugate() for v in Z[n - 1 : m : -1]))
  )
  X.append(Z[m].real / Z[m].imag)

  # 3. Pakk reell IFFT av lengde N inn i én kompleks IFFT av lengde N/2
  W = [
      (a + b) + (a - b) * complex(w.imag, w.real)
      for a, b, w in zip(X[:m], (v.conjugate() for v in X[m:0:-1]), w_fwd)
  ]
  w_inv = [v.conjugate() for v in w_fwd[::2]]
  x_packed = stockham_fft(W, w_inv)

  # 4. Skaler med 1/N og pakk ut x[2k] (reell) og x[2k+1] (imaginær)
  inv_n = 1.0 / n
  out = [f"{round(v.real * inv_n)} {round(v.imag * inv_n)}" for v in x_packed]
  sys.stdout.write(" ".join(out) + "\n")


if __name__ == "__main__":
  solve()
