import sys


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    k = int(data[0])
    n = int(data[1])

    active = []
    idx = 2
    for _ in range(k):
        sym = data[idx]
        length = int(data[idx + 1])
        idx += 2
        if length > 0:
            active.append((length, sym))

    bitstring = data[idx]

    # Sorter på bitlengde stigende, deretter alfabetisk (ASCII)
    active.sort()

    # Tildel kanoniske koder (RFC 1951) og bygg oppslagstabeller per bitlengde
    first_code = [0] * 16
    count = [0] * 16
    offset = [0] * 16
    symbols = [sym for _, sym in active]

    code = 0
    prev_len = 0
    for i, (length, _) in enumerate(active):
        if i == 0:
            code = 0
        else:
            code = (code + 1) << (length - prev_len)
        if count[length] == 0:
            first_code[length] = code
            offset[length] = i
        count[length] += 1
        prev_len = length

    # Dekod bitstrengen bit for bit i O(1) per bit
    out = []
    cur_code = 0
    cur_len = 0
    for ch in bitstring:
        cur_code = (cur_code << 1) | (ch == "1")
        cur_len += 1
        diff = cur_code - first_code[cur_len]
        if 0 <= diff < count[cur_len]:
            out.append(symbols[offset[cur_len] + diff])
            if len(out) == n:
                break
            cur_code = 0
            cur_len = 0

    sys.stdout.write("".join(out) + "\n")


if __name__ == "__main__":
    solve()
