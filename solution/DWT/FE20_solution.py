import sys

def main():
    data = sys.stdin.buffer.read().split()
    m = int(data[0])
    sp_it = map(int, data[1:m + 1])
    dp_it = map(int, data[m + 1:])
    sp0 = next(sp_it)
    dp0 = next(dp_it)
    s_prev = sp0 - ((dp0 + dp0 + 2) >> 2)
    dp_prev = dp0
    out = []
    append = out.append
    for sp_cur, dp_cur in zip(sp_it, dp_it):
        s_cur = sp_cur - ((dp_prev + dp_cur + 2) >> 2)
        d_prev = dp_prev + ((s_prev + s_cur) >> 1)
        append(f"{s_prev} {d_prev}")
        s_prev = s_cur
        dp_prev = dp_cur
    append(f"{s_prev} {dp_prev + s_prev}")
    sys.stdout.write(" ".join(out) + "\n")

if __name__ == "__main__":
    main()
