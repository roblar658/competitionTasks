import sys


def main():
    s = sys.stdin.read().split()[1]
    data = bytes.fromhex(s).replace(b"\xff\x00", b"\x00")
    n = len(data)
    find = data.find
    segs = []
    append = segs.append
    cur = 0
    i = 0
    exp = 0
    midx = 0
    err = 0
    eoi = False
    while True:
        j = find(255, i)
        if j < 0:
            cur += n - i
            break
        cur += j - i
        i = j + 1
        while i < n and data[i] == 255:
            i += 1
        if i == n:
            break
        m = data[i]
        i += 1
        midx += 1
        if 0xD0 <= m <= 0xD7:
            append(cur)
            cur = 0
            if m - 0xD0 != exp and not err:
                err = midx
            exp = (exp + 1) & 7
        elif m == 0xD9:
            append(cur)
            eoi = True
            break
        else:
            if not err:
                err = midx
    if not eoi:
        append(cur)
        if not err:
            err = midx + 1
    status = f"ERR {err}" if err else "OK"
    sys.stdout.write(
        f"{len(segs)} {sum(segs)}\n{' '.join(map(str, segs))}\n{status}\n"
    )


if __name__ == "__main__":
    main()
