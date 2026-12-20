import sys


def solve() -> None:
    data = list(map(int, sys.stdin.buffer.read().split()))
    if not data:
        return
    n = data[0]
    eps = data[1]
    y = data[2 : 2 + n]

    starts = []
    st_append = starts.append

    if eps == 0:
        l = 0
        while l < n:
            st_append(l)
            if l + 1 >= n:
                break
            dy = y[l + 1] - y[l]
            py = y[l + 1]
            r = l + 2
            while r < n and y[r] - py == dy:
                py = y[r]
                r += 1
            l = r
        sys.stdout.write(f"{len(starts)}\n{' '.join(map(str, starts))}\n")
        return

    # Pre-allocated fixed-size ring/slice buffers (zero list allocation per segment!)
    ux = [0] * n
    uy = [0] * n
    lx = [0] * n
    ly = [0] * n
    l = 0

    while l < n:
        st_append(l)
        if l + 1 >= n:
            break

        yl = y[l]
        yl1 = y[l + 1]
        u0y = yl + eps
        l0y = yl - eps
        u1y = yl1 + eps
        l1y = yl1 - eps

        ux[0] = l
        uy[0] = u0y
        ux[1] = l + 1
        uy[1] = u1y
        uh = 0
        ut = 1

        lx[0] = l
        ly[0] = l0y
        lx[1] = l + 1
        ly[1] = l1y
        lh = 0
        lt = 1

        min_x0 = l
        min_y0 = u0y
        min_dx = 1
        min_dy = l1y - u0y
        min_e = eps
        min_rhs = min_dy

        max_x0 = l
        max_y0 = l0y
        max_dx = 1
        max_dy = u1y - l0y
        max_e = eps
        max_rhs = max_dy

        r = l + 2
        while r < n:
            yr = y[r]
            min_rhs += min_dy
            max_rhs += max_dy

            d1 = min_dx * (yr - min_y0) - min_rhs
            if d1 < -min_e:
                break
            d2 = max_dx * (yr - max_y0) - max_rhs
            if d2 > max_e:
                break

            un_y = yr + eps
            ln_y = yr - eps

            if d1 > min_e:
                while uh < ut and (ux[uh + 1] - ux[uh]) * (ln_y - uy[uh]) - (uy[uh + 1] - uy[uh]) * (r - ux[uh]) >= 0:
                    uh += 1
                min_x0 = ux[uh]
                min_y0 = uy[uh]
                min_dx = r - min_x0
                min_dy = ln_y - min_y0
                min_e = min_dx * eps
                min_rhs = min_dy * min_dx

            if d2 < -max_e:
                while lh < lt and (lx[lh + 1] - lx[lh]) * (un_y - ly[lh]) - (ly[lh + 1] - ly[lh]) * (r - lx[lh]) <= 0:
                    lh += 1
                max_x0 = lx[lh]
                max_y0 = ly[lh]
                max_dx = r - max_x0
                max_dy = un_y - max_y0
                max_e = max_dx * eps
                max_rhs = max_dy * max_dx

            while ut > uh and (ux[ut] - ux[ut - 1]) * (un_y - uy[ut - 1]) - (uy[ut] - uy[ut - 1]) * (r - ux[ut - 1]) <= 0:
                ut -= 1
            ut += 1
            ux[ut] = r
            uy[ut] = un_y

            while lt > lh and (lx[lt] - lx[lt - 1]) * (ln_y - ly[lt - 1]) - (ly[lt] - ly[lt - 1]) * (r - lx[lt - 1]) >= 0:
                lt -= 1
            lt += 1
            lx[lt] = r
            ly[lt] = ln_y

            r += 1
        l = r

    sys.stdout.write(f"{len(starts)}\n{' '.join(map(str, starts))}\n")


if __name__ == "__main__":
    solve()
