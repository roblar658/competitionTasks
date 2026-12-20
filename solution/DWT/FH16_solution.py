import sys
from itertools import repeat
from operator import add

INF = 10**18


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    it = iter(map(int, data))
    B = next(it)
    R_tot = next(it)

    orig_bands = []
    pruned_bands = []
    min_bits_sum = 0
    for _ in range(B):
        k = next(it)
        pts = [(next(it), next(it)) for _ in range(k)]
        orig_bands.append(pts)
        # Keep only options <= R_tot, then Pareto prune:
        # Sort by (bits, dist, idx) -> keep strictly decreasing dist!
        valid = sorted((b, d, j) for j, (b, d) in enumerate(pts) if b <= R_tot)
        if not valid:
            print("IMPOSSIBLE")
            return
        min_b = valid[0][0]
        min_bits_sum += min_b
        pareto = []
        best_d = INF
        for b, d, _j in valid:
            if d < best_d:
                best_d = d
                pareto.append((b - min_b, d))
        pruned_bands.append((min_b, pareto))

    R_eff = R_tot - min_bits_sum
    if R_eff < 0:
        print("IMPOSSIBLE")
        return

    # Backward exact-bits DP on shifted budget [0..R_eff]:
    # dp[i][r] = min distortion for bands i..B-1 using EXACTLY r shifted bits
    _map = map
    _min = min
    _add = add
    _repeat = repeat

    dp_layers = [None] * (B + 1)
    cur = [INF] * (R_eff + 1)
    cur[0] = 0
    dp_layers[B] = cur
    cur_max_r = 0

    for i in range(B - 1, -1, -1):
        _mb, pareto = pruned_bands[i]
        # pareto[0] always has shifted bit == 0
        max_b = pareto[-1][0]
        nxt_max_r = _min(R_eff, cur_max_r + max_b)
        d0 = pareto[0][1]
        # Initialize from b = 0 option
        nxt = [INF] * (R_eff + 1)
        if cur_max_r == 0:
            nxt[0] = cur[0] + d0
        else:
            nxt[: cur_max_r + 1] = _map(_add, cur[: cur_max_r + 1], _repeat(d0))

        for b, d in pareto[1:]:
            if b > nxt_max_r:
                break
            hi = _min(R_eff, cur_max_r + b) + 1
            src_len = hi - b
            nxt[b:hi] = _map(_min, nxt[b:hi], _map(_add, cur[:src_len], _repeat(d)))

        dp_layers[i] = nxt
        cur = nxt
        cur_max_r = nxt_max_r

    # Find min (dist, r_eff)
    best_d = INF
    best_r = 0
    dp0 = dp_layers[0]
    for r in range(cur_max_r + 1):
        v = dp0[r]
        if v < best_d:
            best_d = v
            best_r = r

    if best_d >= INF:
        print("IMPOSSIBLE")
        return

    # Reconstruct lexicographically smallest choice vector using orig_bands
    choices = []
    rem_r = best_r
    rem_d = best_d
    for i in range(B):
        min_b = pruned_bands[i][0]
        nxt_dp = dp_layers[i + 1]
        for j, (b, d) in enumerate(orig_bands[i]):
            sb = b - min_b
            if 0 <= sb <= rem_r and nxt_dp[rem_r - sb] + d == rem_d:
                choices.append(j)
                rem_r -= sb
                rem_d -= d
                break

    total_bits = best_r + min_bits_sum
    sys.stdout.write(f"{best_d} {total_bits}\n{' '.join(map(str, choices))}\n")


if __name__ == "__main__":
    main()
