import sys


def main():
    raw = sys.stdin.buffer.read().replace(b"-", b"")
    lines = raw.splitlines()
    f_cnt, m = map(int, lines[0].split())

    z16 = b" 0" * 16
    z4 = b" 0" * 4
    z2 = b" 0 0"
    q4_ones = {}
    for a in (0, 1):
        ca = b" 1" if a else b" 0"
        for b in (0, 1):
            cb = ca + (b" 1" if b else b" 0")
            for c in (0, 1):
                cc = cb + (b" 1" if c else b" 0")
                for d in (0, 1):
                    q4_ones[cc + (b" 1" if d else b" 0")] = a + b + c + d
    q4_get = q4_ones.get

    out = []
    tot_bv = tot_c1 = tot_rz = tot_sbv = tot_sc1 = 0
    has_multispace = b"  " in raw or b"\t" in raw

    if not has_multispace:
        for i in range(1, f_cnt + 1):
            s = b" " + lines[i].strip()
            slen = len(s)
            p = slen
            while p >= 32 and s[p - 32 : p] == z16:
                p -= 32
            while p >= 8 and s[p - 8 : p] == z4:
                p -= 8
            if p >= 4 and s[p - 4 : p] == z2:
                p -= 4

            rzero = (slen - p) >> 1
            active = m - rzero

            c1 = 0
            sc1 = 0
            while p >= 8:
                ones = q4_get(s[p - 8 : p])
                if ones is None:
                    break
                p -= 8
                c1 += 1
                sc1 += ones

            bv2 = active - (c1 << 2)
            bv = bv2 >> 1
            if bv2:
                sbv = bv2 - (s[:p] + b" ").replace(b" ", b"  ").count(b" 0 ")
            else:
                sbv = 0

            tot_bv += bv
            tot_c1 += c1
            tot_rz += rzero
            tot_sbv += sbv
            tot_sc1 += sc1
            out.append(f"{bv} {c1} {rzero} {sbv} {sc1}")
    else:
        zero = b"0"
        c1_set = {b"0", b"1"}
        for i in range(1, f_cnt + 1):
            toks = lines[i].split()
            pos = m
            while pos >= 2 and toks[pos - 1] == zero and toks[pos - 2] == zero:
                pos -= 2
            active = pos
            rzero = m - active
            c1 = 0
            while (
                pos >= 4
                and toks[pos - 1] in c1_set
                and toks[pos - 2] in c1_set
                and toks[pos - 3] in c1_set
                and toks[pos - 4] in c1_set
            ):
                pos -= 4
                c1 += 1
            bv = pos >> 1
            sbv = pos - toks[:pos].count(zero) if pos else 0
            sc1 = (active - pos) - toks[pos:active].count(zero) if c1 else 0
            tot_bv += bv
            tot_c1 += c1
            tot_rz += rzero
            tot_sbv += sbv
            tot_sc1 += sc1
            out.append(f"{bv} {c1} {rzero} {sbv} {sc1}")

    out.append(f"{tot_bv} {tot_c1} {tot_rz} {tot_sbv} {tot_sc1}\n")
    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    main()
