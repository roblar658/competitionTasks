import sys


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    if not lines:
        return

    q = int(lines[0])
    t60 = 1 << 60
    w = {str(i).encode(): 1 << (60 - i) for i in range(1, 61)}
    sh = {str(i).encode(): 60 - i for i in range(1, 61)}

    get_w = w.__getitem__
    get_sh = sh.__getitem__
    _sum = sum
    _min = min
    _map = map
    _set = set

    out = []
    append = out.append

    for line in lines[1 : q + 1]:
        parts = line.split()
        del parts[0]

        s = _sum(_map(get_w, parts))
        if s > t60:
            append("UMULIG")
        elif s == t60:
            append("KOMPLETT 0")
        else:
            append(f"GYLDIG {(t60 - s) >> _min(_map(get_sh, _set(parts)))}")

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
