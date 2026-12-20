import sys


def main() -> None:
    tokens = sys.stdin.read().split()
    k = int(tokens[0])
    items = [(int(tokens[2 * i + 2]), tokens[2 * i + 1]) for i in range(k)]
    msg = tokens[2 * k + 1]
    items.sort()

    code = 0
    prev_len = 0
    trans = {}
    out_lines = []
    for idx, (length, sym) in enumerate(items):
        if idx == 0:
            code = 0
        else:
            code = (code + 1) << (length - prev_len)
        prev_len = length
        bits = f"{code:0{length}b}"
        out_lines.append(f"{sym} {bits}")
        trans[ord(sym)] = bits

    out_lines.append(msg.translate(trans))
    sys.stdout.write("\n".join(out_lines) + "\n")


if __name__ == "__main__":
    main()
