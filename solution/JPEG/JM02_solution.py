import sys


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    m_blocks, s_scans = map(int, lines[0].split())

    # Read S scans FIRST so we know exact needed bitplanes
    scans = []
    used_planes = set()
    for si in range(1 + m_blocks, 1 + m_blocks + s_scans):
        ss, se, ah, al = map(int, lines[si].split())
        scans.append((ss, se, ah, al))
        used_planes.add(al)
        if ah:
            used_planes.add(ah)

    planes = sorted(used_planes)
    n_planes = len(planes)
    p_idx = {b: i for i, b in enumerate(planes)}
    thresholds = [1 << b for b in planes]

    # Map each abs value 1..1023 -> highest active plane index (-1 if below all thresholds)
    # Using MSB bucket + backward OR suffix per block avoids inner per-coeff plane loops!
    val_top = [-1] * 1024
    for v in range(1, 1024):
        top = -1
        for pi in range(n_planes):
            if v >= thresholds[pi]:
                top = pi
        val_top[v] = top

    ge_mask = [[0] * m_blocks for _ in range(n_planes)]
    col_nz = [[] for _ in range(64)]
    col_sse = [0] * 64
    col_top_cnt = [[0] * 64 for _ in range(n_planes)]
    bits = [1 << i for i in range(63)]
    zero_b = b"0"

    for m in range(m_blocks):
        toks = lines[1 + m].split()
        eq = [0] * n_planes
        for k0 in range(63):
            tok = toks[k0]
            if tok != zero_b:
                v = int(tok)
                if v < 0:
                    v = -v
                if v:
                    k = k0 + 1
                    col_nz[k].append(v)
                    col_sse[k] += v * v
                    top = val_top[v]
                    if top >= 0:
                        eq[top] |= bits[k0]
                        col_top_cnt[top][k] += 1
        acc = 0
        for pi in range(n_planes - 1, -1, -1):
            acc |= eq[pi]
            ge_mask[pi][m] = acc

    # Suffix sum col_top_cnt -> col_ge_cnt in O(n_planes * 63)
    col_ge_cnt = [[0] * 64 for _ in range(n_planes)]
    for k in range(1, 64):
        acc = 0
        for pi in range(n_planes - 1, -1, -1):
            acc += col_top_cnt[pi][k]
            col_ge_cnt[pi][k] = acc

    total_sse = sum(col_sse)
    out = []

    for ss, se, ah, al in scans:
        width = se - ss + 1
        band_mask = ((1 << width) - 1) << (ss - 1)
        tokens = 0
        eobn_runs = 0
        eobrun = 0
        pl = p_idx[al]
        masks_al = ge_mask[pl]

        if ah == 0:
            refine_bits = 0
            if width <= 16:
                for mask in masks_al:
                    sig = mask & band_mask
                    if not sig:
                        eobrun += 1
                        if eobrun == 16383:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                    else:
                        if eobrun:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                        tokens += sig.bit_count()
                        if sig.bit_length() < se:
                            eobrun += 1
            else:
                ss_m2 = ss - 2
                for mask in masks_al:
                    sig = mask & band_mask
                    if not sig:
                        eobrun += 1
                        if eobrun == 16383:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                    else:
                        if eobrun:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                        k_last = sig.bit_length()
                        if k_last - ss < 16:
                            tokens += sig.bit_count()
                        else:
                            cnt = sig.bit_count()
                            prev = ss_m2
                            rem = sig
                            while rem:
                                lsb = rem & -rem
                                p = lsb.bit_length() - 1
                                gap = p - prev - 1
                                if gap >= 16:
                                    cnt += gap >> 4
                                prev = p
                                rem ^= lsb
                            tokens += cnt
                        if k_last < se:
                            eobrun += 1
        else:
            refine_bits = sum(col_ge_cnt[pl][ss : se + 1])
            masks_ah = ge_mask[p_idx[ah]]
            if width <= 16:
                for m in range(m_blocks):
                    nsig = (masks_al[m] ^ masks_ah[m]) & band_mask
                    if not nsig:
                        eobrun += 1
                        if eobrun == 16383:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                    else:
                        if eobrun:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                        tokens += nsig.bit_count()
                        if nsig.bit_length() < se:
                            eobrun += 1
            else:
                ss_m2 = ss - 2
                for m in range(m_blocks):
                    ml = masks_al[m] & band_mask
                    nsig = ml ^ (masks_ah[m] & band_mask)
                    if not nsig:
                        eobrun += 1
                        if eobrun == 16383:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                    else:
                        if eobrun:
                            tokens += 1
                            eobn_runs += 1
                            eobrun = 0
                        k_new = nsig.bit_length()
                        if k_new - ss < 16:
                            tokens += nsig.bit_count()
                        else:
                            cnt = nsig.bit_count()
                            zero_mask = band_mask ^ ml
                            prev = ss_m2
                            rem = nsig
                            while rem:
                                lsb = rem & -rem
                                p = lsb.bit_length() - 1
                                if p - prev > 16:
                                    between = ((1 << p) - 1) ^ ((1 << (prev + 1)) - 1)
                                    z = (zero_mask & between).bit_count()
                                    if z >= 16:
                                        cnt += z >> 4
                                prev = p
                                rem ^= lsb
                            tokens += cnt
                        if k_new < se:
                            eobrun += 1

        if eobrun:
            tokens += 1
            eobn_runs += 1

        if al == 0:
            for k in range(ss, se + 1):
                total_sse -= col_sse[k]
                col_sse[k] = 0
        else:
            rem_mask = (1 << al) - 1
            for k in range(ss, se + 1):
                ns = 0
                for v in col_nz[k]:
                    r = v & rem_mask
                    if r:
                        ns += r * r
                total_sse += ns - col_sse[k]
                col_sse[k] = ns

        out.append(f"{tokens} {eobn_runs} {refine_bits} {total_sse}")

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
