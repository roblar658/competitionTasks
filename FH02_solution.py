from decimal import Decimal, MAX_EMAX, MIN_EMIN, ROUND_FLOOR, localcontext
import sys


def solve() -> None:
  nums = list(map(int, sys.stdin.buffer.read().split()))
  if not nums:
    return

  R, C = nums[0], nums[1]
  n = R * C
  A = nums[2 : 2 + n]
  B = nums[2 + n : 2 + 2 * n]

  min_a, max_a = min(A), max(A)
  min_b, max_b = min(B), max(B)
  m_a, m_b = -min_a, -min_b
  span_a, span_b = max_a - min_a, max_b - min_b

  sum_a = sum(A)
  sum_b = sum(B)
  max_coeff = min(
      (sum_a + m_a * n) * span_b,
      span_a * (sum_b + m_b * n),
  )
  W = len(str(max(max_coeff, span_a, span_b)))
  fmt = [f"{v:0{W}d}" for v in range(max(span_a, span_b) + 1)]

  # Pakk kun R x C (ingen flislegging) med radavstand S = 2*C
  S = 2 * C
  pad = "0" * (W * C)
  a_fmt = [fmt[x + m_a] for x in A]
  sa = pad.join("".join(a_fmt[i : i + C]) for i in range(0, n, C))

  b_fmt = [fmt[x + m_b] for x in B[::-1]]
  sb = pad.join("".join(b_fmt[i : i + C]) for i in range(0, n, C))

  shift_r = R * S * W
  shift_c = C * W

  with localcontext() as ctx:
    ctx.prec = len(sa) + len(sb) + 10
    ctx.Emax = MAX_EMAX
    ctx.Emin = MIN_EMIN

    # 1) C-implementert NTT på to halvstore tall
    prod = Decimal(sa) * Decimal(sb)

    # 2) Fold rader (mod R) og kolonner (mod C) i C uten mente/overflyt
    high = prod.scaleb(-shift_r).to_integral_value(rounding=ROUND_FLOOR)
    p1 = (prod - high.scaleb(shift_r)) + high
    p2 = p1 + p1.scaleb(-shift_c).to_integral_value(rounding=ROUND_FLOOR)

  # Kun 1/3 så mange siffer å formatere til streng
  L = shift_r
  s = str(p2).zfill(L)

  best_chunk = ""
  best_u = 0
  best_j = 0
  step = S * W
  cw = shift_c
  start = L - cw

  for u in range(R):
    row_s = s[start : start + cw]
    row_chunks = [row_s[i : i + W] for i in range(0, cw, W)]
    row_best = max(row_chunks)
    if row_best > best_chunk:
      best_chunk = row_best
      best_u = u
      best_j = row_chunks.index(row_best)
    start -= step

  best_dr = (best_u + 1) % R
  best_dc = (-best_j) % C
  offset = m_b * sum_a + m_a * sum_b + m_a * m_b * n
  print(f"{best_dr} {best_dc} {int(best_chunk) - offset}")


if __name__ == "__main__":
  solve()
