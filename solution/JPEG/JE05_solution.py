import sys


def main():
    lines = sys.stdin.read().splitlines()
    t_vals = []
    for i in range(8):
        t_vals.extend(map(int, lines[i].split()))
    c_vals = []
    for i in range(8, 16):
        c_vals.extend(map(int, lines[i].split()))
    q_num = int(lines[16])
    q_lines = lines[17 : 17 + q_num]

    items = []
    min_qs = []
    for i in range(1, 64):
        a = abs(c_vals[i])
        if a:
            t = t_vals[i]
            if a >= 128:
                mq = 1
            else:
                s_max = (200 * a + 49) // t
                if s_max >= 5000:
                    mq = 1
                elif s_max >= 100:
                    mq = 5000 // (s_max + 1) + 1
                else:
                    mq = 100 - (s_max >> 1)
            items.append((mq, t, a))
            min_qs.append(mq)

    items.sort()
    min_qs.sort()
    m = len(min_qs)

    ans = {}
    for ln in set(q_lines):
        if ln[0] == "M":
            k = int(ln[2:])
            if k == 0:
                ans[ln] = "1"
            elif k <= m:
                ans[ln] = str(min_qs[k - 1])
            else:
                ans[ln] = "-1"
        else:
            q = int(ln[2:])
            s = 5000 // q if q < 50 else 200 - 2 * q
            nz = 0
            l1 = 0
            for mq, t, a in items:
                if mq > q:
                    break
                qe = (t * s + 50) // 100
                if qe < 1:
                    qe = 1
                elif qe > 255:
                    qe = 255
                l1 += (a + (qe >> 1)) // qe
                nz += 1
            ans[ln] = f"{nz} {l1}"

    sys.stdout.write("\n".join(map(ans.__getitem__, q_lines)) + "\n")


if __name__ == "__main__":
    main()
