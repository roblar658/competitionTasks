from collections import Counter
import sys


def main():
    raw_lines = sys.stdin.read().splitlines()
    q = int(raw_lines[0])
    lines = raw_lines[1 : q + 1]
    cnt = Counter(lines)

    out_map = {}
    tot_bits = 0
    cnt_e = 0
    for ln, freq in cnt.items():
        if ln[0] == "E":
            v = int(ln[2:])
            cnt_e += freq
            if v == 0:
                out_map[ln] = "0 -"
            elif v > 0:
                s = v.bit_length()
                tot_bits += freq * s
                out_map[ln] = f"{s} {v:b}"
            else:
                s = (-v).bit_length()
                tot_bits += freq * s
                out_map[ln] = f"{s} {v + (1 << s) - 1:0{s}b}"
        else:
            if ln[2] == "0":
                out_map[ln] = "0"
            else:
                _, ss, bits = ln.split()
                s = int(ss)
                u = int(bits, 2)
                if u < (1 << (s - 1)):
                    u -= (1 << s) - 1
                out_map[ln] = str(u)

    res = list(map(out_map.__getitem__, lines))
    res.append(f"{tot_bits} {11 * cnt_e - tot_bits}\n")
    sys.stdout.write("\n".join(res))


if __name__ == "__main__":
    main()
