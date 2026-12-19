import heapq
import math
import sys


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    N = int(data[0])
    c0 = int(data[1])
    c1 = int(data[2])
    w = [int(x) for x in data[3 : 3 + N]]

    g = math.gcd(c0, c1)
    c0 //= g
    c1 //= g

    # Spesialtilfelle 1: c0 == c1 -> Huffman i O(N log N)
    if c0 == c1:
        heapq.heapify(w)
        ans = 0
        while len(w) > 1:
            x = heapq.heappop(w) + heapq.heappop(w)
            ans += x
            heapq.heappush(w, x)
        print(ans * g)
        return

    w.sort(reverse=True)

    # Spesialtilfelle 2: like vekter -> Varn-grådig i O(N log N)
    if w[0] == w[-1]:
        hq = [0]
        heappush = heapq.heappush
        heappop = heapq.heappop
        for _ in range(N - 1):
            d = heappop(hq)
            heappush(hq, d + c0)
            heappush(hq, d + c1)
        print(sum(hq) * w[0] * g)
        return

    # Suffikssummer og eksakte Shannon-entropier H[r]
    S = [0] * (N + 1)
    for i in range(N - 1, -1, -1):
        S[i] = S[i + 1] + w[i]

    log = math.log
    H = [0.0] * (N + 1)
    for r in range(N):
        sr = S[r]
        H[r] = sum(w[i] * log(sr / w[i]) for i in range(r, N))

    # Finn roten rho til rho^c0 + rho^c1 = 1 med Newtons metode
    rho = 0.8
    for _ in range(20):
        fval = rho**c0 + rho**c1 - 1.0
        dfval = c0 * (rho ** (c0 - 1)) + c1 * (rho ** (c1 - 1))
        rho -= fval / dfval

    inv_r1 = 1.0 / rho
    inv_rc0 = rho ** (-c0)
    inv_neg_ln_r = -1.0 / log(rho)

    r1 = rho
    r2 = r1 * r1
    r3 = r2 * r1
    P_lo = [a0 + a1 * r1 for a1 in range(32) for a0 in range(32)]
    P_hi = [a2 * r2 + a3 * r3 for a3 in range(32) for a2 in range(32)]

    def lb_fn(k: int, state: int, a0: int) -> float:
        rem_P = P_lo[state & 1023] + P_hi[state >> 10]
        r = k
        base = 0
        if state == a0:
            lim = k + (a0 - 1 if k + a0 < N else a0)
            while r < lim and w[r] * rem_P > S[r]:
                r += 1
                rem_P -= 1.0
            if r == lim and r < N:
                base = c0 * S[r]
                rem_P *= inv_rc0
                while r < N and w[r] * rem_P > S[r]:
                    r += 1
                    rem_P -= 1.0
        else:
            lim = k + a0
            while r < lim and w[r] * rem_P > S[r]:
                r += 1
                rem_P -= 1.0
            if r == lim and r < N:
                base = S[r]
                rem_P *= inv_r1
                while r < N and w[r] * rem_P > S[r]:
                    r += 1
                    rem_P -= 1.0
        if r == N:
            return float(base)
        val = (H[r] - S[r] * log(rem_P)) * inv_neg_ln_r
        return base + val if val > 0.0 else float(base)

    shift0 = 5 * (c0 - 1)
    shift1 = 5 * (c1 - 1)
    root = (1 << 25) | (1 << 5)

    # Steg 1: Rask beam search (bredde 8) for tett initial øvre grense ub
    BEAM = 8
    ub = 1 << 60
    layers = [{} for _ in range(2 * N)]
    layers[1][root] = 0

    for s in range(1, 2 * N):
        layer = layers[s]
        if not layer:
            continue
        layers[s] = None
        if len(layer) > BEAM:
            cand = []
            for packed, cost in layer.items():
                k = packed & 31
                state = (packed >> 5) & 0xFFFFF
                cand.append((cost + lb_fn(k, state, state & 31), cost, packed))
            cand.sort()
            items = [(packed, cost) for _, cost, packed in cand[:BEAM]]
        else:
            items = layer.items()

        for packed, cost in items:
            if cost >= ub:
                continue
            k = packed & 31
            state = (packed >> 5) & 0xFFFFF
            T = packed >> 25
            a0 = state & 31
            max_m = N - T

            nstate = state - 1
            if nstate:
                nk = k + 1
                ncost = cost
                if (nstate & 31) == 0:
                    sk1 = S[nk]
                    while (nstate & 31) == 0:
                        nstate >>= 5
                        ncost += sk1
                if ncost < ub:
                    npacked = (T << 25) | (nstate << 5) | nk
                    nxt = layers[s + 1]
                    prev = nxt.get(npacked)
                    if prev is None or ncost < prev:
                        nxt[npacked] = ncost

            if a0 <= max_m:
                nstate = (state >> 5) + (a0 << shift0) + (a0 << shift1)
                ncost = cost + S[k]
                if a0 == max_m:
                    rem_k = k
                    st = nstate
                    while st:
                        rem_k += st & 31
                        st >>= 5
                        if st:
                            ncost += S[rem_k]
                    if ncost < ub:
                        ub = ncost
                else:
                    if (nstate & 31) == 0:
                        sk = S[k]
                        while (nstate & 31) == 0:
                            nstate >>= 5
                            ncost += sk
                    if ncost < ub:
                        nT = T + a0
                        npacked = (nT << 25) | (nstate << 5) | k
                        nxt = layers[s + a0]
                        prev = nxt.get(npacked)
                        if prev is None or ncost < prev:
                            nxt[npacked] = ncost

    # Steg 2: Eksakt A* beskjært mot ub
    ub_thresh = ub - 0.999
    best_g = {root: 0}
    pq = [(lb_fn(0, 1, 1), 0, root)]
    heappush = heapq.heappush
    heappop = heapq.heappop

    while pq:
        f, cost, packed = heappop(pq)
        if f >= ub_thresh:
            break
        if cost > best_g[packed]:
            continue

        k = packed & 31
        state = (packed >> 5) & 0xFFFFF
        T = packed >> 25
        a0 = state & 31
        max_m = N - T

        # Overgang 1: gjør én node på gjeldende nivå til blad
        nstate = state - 1
        if nstate:
            nk = k + 1
            ncost = cost
            if (nstate & 31) == 0:
                sk1 = S[nk]
                while (nstate & 31) == 0:
                    nstate >>= 5
                    ncost += sk1
            if ncost < ub:
                npacked = (T << 25) | (nstate << 5) | nk
                prev = best_g.get(npacked)
                if prev is None or ncost < prev:
                    best_g[npacked] = ncost
                    nf = ncost + lb_fn(nk, nstate, nstate & 31)
                    if nf < ub_thresh:
                        heappush(pq, (nf, ncost, npacked))

        # Overgang 2: utvid alle gjenværende a0 noder
        if a0 <= max_m:
            nstate = (state >> 5) + (a0 << shift0) + (a0 << shift1)
            ncost = cost + S[k]
            if a0 == max_m:
                rem_k = k
                st = nstate
                while st:
                    rem_k += st & 31
                    st >>= 5
                    if st:
                        ncost += S[rem_k]
                if ncost < ub:
                    ub = ncost
                    ub_thresh = ub - 0.999
            else:
                if (nstate & 31) == 0:
                    sk = S[k]
                    while (nstate & 31) == 0:
                        nstate >>= 5
                        ncost += sk
                if ncost < ub:
                    nT = T + a0
                    npacked = (nT << 25) | (nstate << 5) | k
                    prev = best_g.get(npacked)
                    if prev is None or ncost < prev:
                        best_g[npacked] = ncost
                        nf = ncost + lb_fn(k, nstate, nstate & 31)
                        if nf < ub_thresh:
                            heappush(pq, (nf, ncost, npacked))

    print(ub * g)


if __name__ == "__main__":
    solve()
