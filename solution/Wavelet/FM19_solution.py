import math
import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    n = int(data[0])
    levels = int(data[1])
    p = int(data[2])
    a = list(map(int, data[3 : 3 + n]))

    sumprod = math.sumprod
    d_energies = [0] * levels
    for lv in range(levels):
        ev = a[0::2]
        od = a[1::2]
        d = [u - v for u, v in zip(ev, od)]
        d_energies[lv] = sumprod(d, d)
        a = [(u + v) >> 1 for u, v in zip(ev, od)]

    bands = [(sumprod(a, a), 0, f"A{levels}")]
    for step in range(levels):
        lv_num = levels - step
        bands.append((d_energies[lv_num - 1], step + 1, f"D{lv_num}"))

    tot = sum(b[0] for b in bands)
    if tot == 0:
        sys.stdout.write("0\nNONE\n")
        return

    bands.sort(key=lambda b: (-b[0], b[1]))
    target = p * tot
    cum = 0
    chosen = []
    for e, _, name in bands:
        cum += e
        chosen.append(name)
        if 100 * cum >= target:
            break

    sys.stdout.write(f"{len(chosen)}\n{' '.join(chosen)}\n")


if __name__ == "__main__":
    main()
