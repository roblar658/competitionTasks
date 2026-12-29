import sys


def solve() -> None:
    raw = sys.stdin.buffer.read()
    first, _, rest = raw.partition(b"\n")
    _n, q2, q_max = map(int, first.split())
    if q_max <= q2:
        sys.stdout.write("SINGLE\n")
        return

    # Deduplicate raw byte tokens BEFORE calling int() (up to 12x fewer int parses)
    vals = list(map(int, set(rest.split())))
    lo = min(vals)
    hi = max(vals)
    span = hi - lo + 1
    if span <= 1:
        sys.stdout.write("SINGLE\n")
        return

    h = q2 >> 1
    off = q2 - 1 - h

    # Precompute numerators for O(1) exact covered_bins(q1) = idx_le(hi) - idx_le(lo - 1)
    lom1 = lo - 1
    hi_neg = hi < 0
    lo_neg = lom1 < 0
    hi_num = ((-hi - 1) * q2 + off) if hi_neg else (hi * q2 + off)
    lo_num = ((-lom1 - 1) * q2 + off) if lo_neg else (lom1 * q2 + off)

    cands = []
    for q1 in range(q2 + 1, q_max + 1):
        i_hi = -(hi_num // q1 + 1) if hi_neg else (hi_num // q1)
        i_lo = -(lo_num // q1 + 1) if lo_neg else (lo_num // q1)
        cov = i_hi - i_lo
        if cov < span:
            cands.append((cov, -q1, q1))

    if not cands:
        sys.stdout.write("SINGLE\n")
        return

    cands.sort()

    # S(q1, q2) is symmetric around 0 and always contains 0;
    # for q1 > q2 and z >= 0: z in S(q1, q2) <=> (z * q2 + off) % q1 < q2
    abs_set = {abs(v) for v in vals}
    abs_set.discard(0)
    rz = [z * q2 + off for z in abs_set]

    for cov, _neg_q1, q1 in cands:
        for x in rz:
            if x % q1 >= q2:
                break
        else:
            sys.stdout.write(f"{q1} {cov} {span - cov}\n")
            return

    sys.stdout.write("SINGLE\n")


if __name__ == "__main__":
    solve()
