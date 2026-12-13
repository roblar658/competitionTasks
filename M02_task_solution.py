import sys


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    k = int(data[0])
    symbols = sorted(
        (int(data[i + 1]), data[i]) for i in range(1, 2 * k + 1, 2)
    )

    trans: dict[int, str] = {}
    out: list[str] = []
    code = 0
    prev_len = symbols[0][0]

    for i, (length, sym) in enumerate(symbols):
        if i:
            code = (code + 1) << (length - prev_len)
            prev_len = length
        bitcode = f"{code:0{length}b}"
        trans[ord(sym)] = bitcode
        out.append(f"{sym} {bitcode}")

    out.append(data[2 * k + 1].translate(trans))
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
