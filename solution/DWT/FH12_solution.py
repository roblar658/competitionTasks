import sys
from itertools import repeat
from operator import add, rshift, sub


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    R = int(data[0])
    C = int(data[1])
    L = int(data[2])
    nums = list(map(int, data[3 : 3 + R * C]))
    mat = [nums[i * C : (i + 1) * C] for i in range(R)]

    dims = [(R, C)]
    r, c = R, C
    for _ in range(L - 1):
        r = (r + 1) >> 1
        c = (c + 1) >> 1
        dims.append((r, c))

    _map = map
    _add = add
    _sub = sub
    _rshift = rshift
    r1 = repeat(1)
    r2 = repeat(2)

    for r, c in reversed(dims):
        # 1. Columns (vectorized across row slices, zero transpose!)
        if r >= 2:
            ms = (r + 1) >> 1
            md = r >> 1
            s_rows = [mat[i][:c] for i in range(ms)]
            d_rows = [mat[ms + i][:c] for i in range(md)]

            # Undo update: s[i] -= (d[max(i-1,0)] + d[min(i,md-1)] + 2) >> 2
            md1 = md - 1
            for i in range(ms):
                dl = d_rows[i - 1] if i > 0 else d_rows[0]
                dr = d_rows[i] if i < md else d_rows[md1]
                s_rows[i] = list(_map(_sub, s_rows[i], _map(_rshift, _map(_add, _map(_add, dl, dr), r2), r2)))

            # Undo predict: d[i] += (s[i] + s[min(i+1, ms-1)]) >> 1
            ms1 = ms - 1
            for i in range(md):
                sr = s_rows[i + 1] if i < ms1 else s_rows[ms1]
                d_rows[i] = list(_map(_add, d_rows[i], _map(_rshift, _map(_add, s_rows[i], sr), r1)))

            for i in range(ms):
                mat[i << 1][:c] = s_rows[i]
            for i in range(md):
                mat[(i << 1) | 1][:c] = d_rows[i]

        # 2. Rows (vectorized C map)
        if c >= 2:
            ms = (c + 1) >> 1
            odd_c = c & 1
            for i in range(r):
                row = mat[i]
                s = row[:ms]
                d = row[ms:c]
                if odd_c:
                    d_l = [d[0]] + d
                    d_r = d + [d[-1]]
                else:
                    d_l = [d[0]] + d[:-1]
                    d_r = d
                s = list(_map(_sub, s, _map(_rshift, _map(_add, _map(_add, d_l, d_r), r2), r2)))
                if odd_c:
                    s_l = s[:-1]
                    s_r = s[1:]
                else:
                    s_l = s
                    s_r = s[1:]
                    s_r.append(s[-1])
                d = list(_map(_add, d, _map(_rshift, _map(_add, s_l, s_r), r1)))
                row[0:c:2] = s
                row[1:c:2] = d

    sys.stdout.write("\n".join(" ".join(map(str, row)) for row in mat) + "\n")


if __name__ == "__main__":
    main()
