import sys


def main():
    data = list(map(int, sys.stdin.buffer.read().split()))
    t_cnt = data[0]
    psw = data[1]

    idx = 4 * t_cnt - 2
    dp_l = data[idx]
    dp_s = data[idx + 1] + psw
    dp_h = data[idx + 2]
    dp_p = data[idx + 3]

    # Separate preallocated bytearrays storing target ASCII state directly
    bp_ls = bytearray(t_cnt)
    bp_hp = bytearray(t_cnt)

    for t in range(t_cnt - 2, -1, -1):
        idx -= 4
        if dp_l <= dp_s:
            best_ls = dp_l
            bp_ls[t] = 76
        else:
            best_ls = dp_s
            bp_ls[t] = 83
        if dp_h <= dp_p:
            best_hp = dp_h
            bp_hp[t] = 72
        else:
            best_hp = dp_p
            bp_hp[t] = 80
        dp_s = data[idx + 1] + psw + dp_h
        dp_l = data[idx] + best_ls
        dp_p = data[idx + 3] + best_ls
        dp_h = data[idx + 2] + best_hp

    out = bytearray(t_cnt)
    if dp_l <= dp_s:
        cost = dp_l
        st = 76
    else:
        cost = dp_s
        st = 83
    out[0] = st

    for t in range(t_cnt - 1):
        if st == 76 or st == 80:
            st = bp_ls[t]
        elif st == 83:
            st = 72
        else:
            st = bp_hp[t]
        out[t + 1] = st

    w = sys.stdout.buffer.write
    w(f"{cost} {out.count(76)} {out.count(83)} {out.count(72)} {out.count(80)}\n".encode())
    w(out)
    w(b"\n")


if __name__ == "__main__":
    main()
