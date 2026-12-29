import sys


def main():
    toks = sys.stdin.read().split()
    n = int(toks[0])
    data = bytes.fromhex(toks[1])

    bitrates = (32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320)
    srs = (44100, 48000, 32000)
    flen = [0] * 256
    bmap = [0] * 256
    for b2 in range(256):
        bi = b2 >> 4
        si = (b2 >> 2) & 3
        if 1 <= bi <= 14 and si <= 2:
            br = bitrates[bi - 1]
            flen[b2] = (144000 * br) // srs[si] + ((b2 >> 1) & 1)
            bmap[b2] = br

    limit = n - 96
    bad = bytearray(n)
    find = data.find
    start = find(b"\xff", 0)

    while start != -1 and start <= limit:
        if not bad[start] and (data[start + 1] & 0xFE) == 0xFA and flen[data[start + 2]]:
            pos = start
            cnt = 0
            total_br = 0
            mn = 999
            mx = 0
            path = []
            while pos < n:
                if pos > limit or bad[pos] or data[pos] != 0xFF or (data[pos + 1] & 0xFE) != 0xFA:
                    break
                b2 = data[pos + 2]
                fl = flen[b2]
                if fl == 0:
                    break
                nxt = pos + fl
                if nxt > n:
                    break
                br = bmap[b2]
                path.append(pos)
                cnt += 1
                total_br += br
                if br < mn:
                    mn = br
                if br > mx:
                    mx = br
                pos = nxt

            if pos == n and cnt > 0:
                mode = "CBR" if mn == mx else "VBR"
                avg = (100 * total_br + (cnt >> 1)) // cnt
                sys.stdout.write(f"{start} {cnt} {mode} {mn} {mx} {avg}\n")
                return

            bad[start] = 1
            for p in path:
                bad[p] = 1

        start = find(b"\xff", start + 1)


if __name__ == "__main__":
    main()
