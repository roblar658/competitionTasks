import sys


def main():
  data = sys.stdin.read().split()
  if not data:
    return

  n = int(data[0])
  c_leaf = int(data[1])
  c_split = int(data[2])

  grid = []
  idx = 3
  for _ in range(n):
    grid.append([int(x) for x in data[idx : idx + n]])
    idx += n

  def solve(r, c, size):
    # Basistilfælde: 1x1 blok kan ikke splittes yderligere (SSE = 0)
    if size == 1:
      val = grid[r][c]
      return c_leaf, 1, val, val * val

    half = size // 2
    cost1, lc1, s1_1, s2_1 = solve(r, c, half)
    cost2, lc2, s1_2, s2_2 = solve(r, c + half, half)
    cost3, lc3, s1_3, s2_3 = solve(r + half, c, half)
    cost4, lc4, s1_4, s2_4 = solve(r + half, c + half, half)

    # Samlet sum (s1) og kvadratsum (s2) for hele blokken
    s1 = s1_1 + s1_2 + s1_3 + s1_4
    s2 = s2_1 + s2_2 + s2_3 + s2_4
    k = size * size

    # Optimal heltalsværdi v er enten floor(gennemsnit) eller ceil(gennemsnit)
    v1 = s1 // k
    sse1 = s2 - 2 * v1 * s1 + k * v1 * v1

    v2 = v1 + 1
    sse2 = s2 - 2 * v2 * s1 + k * v2 * v2

    leaf_cost = c_leaf + (sse1 if sse1 <= sse2 else sse2)
    split_cost = c_split + cost1 + cost2 + cost3 + cost4

    # Ved lighed foretrækkes bladnode (leaf)
    if leaf_cost <= split_cost:
      return leaf_cost, 1, s1, s2
    return split_cost, lc1 + lc2 + lc3 + lc4, s1, s2

  min_cost, leaf_count, _, _ = solve(0, 0, n)
  print(f"{min_cost} {leaf_count}")


if __name__ == "__main__":
  main()
