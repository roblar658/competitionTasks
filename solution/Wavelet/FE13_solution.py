import sys

def main():
    it = map(int, sys.stdin.buffer.read().split())
    n = next(it)
    m = n >> 1
    s_cur = next(it)
    d_cur = next(it)
    if m == 1:
        dp0 = d_cur - s_cur
        sp0 = s_cur + ((dp0 + dp0 + 2) >> 2)
        sys.stdout.write(f"{sp0}\n{dp0}\n")
        return
    sp = []
    dp = []
    spa = sp.append
    dpa = dp.append
    s_next = next(it)
    d_next = next(it)
    dp_cur = d_cur - ((s_cur + s_next) >> 1)
    dpa(str(dp_cur))
    spa(str(s_cur + ((dp_cur + dp_cur + 2) >> 2)))
    dp_prev = dp_cur
    s_cur = s_next
    d_cur = d_next
    for s_next, d_next in zip(it, it):
        dp_cur = d_cur - ((s_cur + s_next) >> 1)
        dpa(str(dp_cur))
        spa(str(s_cur + ((dp_prev + dp_cur + 2) >> 2)))
        dp_prev = dp_cur
        s_cur = s_next
        d_cur = d_next
    dp_cur = d_cur - s_cur
    dpa(str(dp_cur))
    spa(str(s_cur + ((dp_prev + dp_cur + 2) >> 2)))
    sys.stdout.write(" ".join(sp) + "\n" + " ".join(dp) + "\n")

if __name__ == "__main__":
    main()
