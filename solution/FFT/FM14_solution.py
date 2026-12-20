import sys


def main() -> None:
    lines = [ln.strip() for ln in sys.stdin.buffer.read().splitlines() if ln.strip()]
    if len(lines) < 2:
        return
    text = lines[0]
    pat = lines[1]
    n = len(text)
    m = len(pat)
    if m > n:
        sys.stdout.write("0\nNONE\n")
        return

    num_pos = n - m + 1
    used = set(pat)
    used.discard(63)  # '?'
    if not used:
        sys.stdout.write(f"{num_pos}\n{' '.join(map(str, range(num_pos)))}\n")
        return

    t_counts = {}
    for ch in used:
        cnt = text.count(ch)
        if cnt == 0:
            sys.stdout.write("0\nNONE\n")
            return
        t_counts[ch] = cnt

    # Sort characters by rarest in text first for instant candidate collapse
    used_sorted = sorted(used, key=t_counts.__getitem__)
    t_rev = text[::-1]
    p_rev = pat[::-1]
    base_tbl = bytearray(b"0" * 256)

    t_masks = {}
    p_masks = {}
    for ch in used_sorted:
        base_tbl[ch] = 49  # '1'
        tbl = bytes(base_tbl)
        t_masks[ch] = int(t_rev.translate(tbl), 2)
        p_masks[ch] = int(p_rev.translate(tbl), 2)
        base_tbl[ch] = 48  # '0'

    cand = (1 << num_pos) - 1
    verify_from = len(used_sorted)

    for idx, ch in enumerate(used_sorted):
        tm = t_masks[ch]
        pm = p_masks[ch]
        p_cnt = pm.bit_count()
        t_miss = n - t_counts[ch]

        if t_miss < p_cnt:
            # Sparse non-ch positions in text: eliminate forbidden shifts
            base_tbl[ch] = 49
            pm_rev = int(pat.translate(bytes(base_tbl)), 2)
            base_tbl[ch] = 48
            miss_mask = ((1 << n) - 1) ^ tm
            mm = m - 1
            while miss_mask:
                lsb = miss_mask & -miss_mask
                k = lsb.bit_length() - 1
                if k >= mm:
                    cand &= ~(pm_rev << (k - mm))
                else:
                    cand &= ~(pm_rev >> (mm - k))
                if not cand:
                    sys.stdout.write("0\nNONE\n")
                    return
                miss_mask ^= lsb
        else:
            # Iterate set bits j of pm (positions where pat[j] == ch)
            steps = 0
            rem = pm
            while rem:
                lsb = rem & -rem
                j = lsb.bit_length() - 1
                cand &= tm >> j
                if not cand:
                    sys.stdout.write("0\nNONE\n")
                    return
                rem ^= lsb
                steps += 1
                if (steps & 15) == 0 and cand.bit_count() <= 64:
                    verify_from = idx
                    break
            if verify_from == idx:
                break

        if cand.bit_count() <= 64:
            verify_from = idx + 1
            break

    # Extract surviving candidates and verify against any remaining letters
    rem_chars = used_sorted[verify_from:]
    matches = []
    while cand:
        lsb = cand & -cand
        pos = lsb.bit_length() - 1
        ok = True
        for ch in rem_chars:
            pm = p_masks[ch]
            if ((t_masks[ch] >> pos) & pm) != pm:
                ok = False
                break
        if ok:
            matches.append(str(pos))
        cand ^= lsb

    if not matches:
        sys.stdout.write("0\nNONE\n")
    else:
        sys.stdout.write(f"{len(matches)}\n{' '.join(matches)}\n")


if __name__ == "__main__":
    main()
