import sys

def solve():
    s = sys.stdin.read().strip()
    sb = s.encode("ascii")
    n = len(sb)

    # O(N) Duval Lyndon factorization
    factors = []
    i = 0
    while i < n:
        j = i + 1
        k = i
        while j < n and sb[k] <= sb[j]:
            if sb[k] < sb[j]:
                k = i
            else:
                k += 1
            j += 1
        p = j - k
        while i <= k:
            factors.append((i, i + p))
            i += p

    # Build functional permutation nxt[pos] and prev_char[pos]
    nxt = [0] * n
    last_ch = [0] * n
    for l, r in factors:
        for p in range(l, r - 1):
            nxt[p] = p + 1
        nxt[r - 1] = l
        last_ch[l] = sb[r - 1]
        for p in range(l + 1, r):
            last_ch[p] = sb[p - 1]

    # Prefix doubling on cyclic permutation nxt
    rank = list(sb)
    jump = nxt[:]
    order = list(range(n))
    order.sort(key=rank.__getitem__)

    # Re-index initial ranks
    new_rank = [0] * n
    cls = 0
    prev = rank[order[0]]
    for idx in order:
        v = rank[idx]
        if v != prev:
            cls += 1
            prev = v
        new_rank[idx] = cls
    rank = new_rank
    num_cls = cls + 1

    while num_cls < n:
        keys = [(rank[p] << 12) | rank[jump[p]] for p in range(n)]
        order.sort(key=keys.__getitem__)
        new_rank = [0] * n
        cls = 0
        prev = keys[order[0]]
        for idx in order:
            v = keys[idx]
            if v != prev:
                cls += 1
                prev = v
            new_rank[idx] = cls
        rank = new_rank
        if cls + 1 == num_cls:
            break
        num_cls = cls + 1
        jump = [jump[j] for j in jump]

    bbwt = bytes(last_ch[p] for p in order).decode("ascii")
    sys.stdout.write(f"{len(factors)}\n{bbwt}\n")

if __name__ == "__main__":
    solve()
