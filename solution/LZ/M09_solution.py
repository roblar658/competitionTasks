import sys


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    t = int(tokens[0])
    out = bytearray()
    out_append = out.append
    out_extend = out.extend
    dash = 45
    single = [bytes([i]) for i in range(128)]

    for i in range(1, 3 * t + 1, 3):
        length = int(tokens[i + 1])
        if length:
            offset = int(tokens[i])
            if offset == 1:
                out_extend(single[out[-1]] * length)
            elif length <= offset:
                start = len(out) - offset
                out_extend(out[start : start + length])
            else:
                pat = bytes(out[-offset:])
                q, r = divmod(length, offset)
                out_extend(pat * q)
                if r:
                    out_extend(pat[:r])
        ch = tokens[i + 2][0]
        if ch != dash:
            out_append(ch)

    out_append(10)
    sys.stdout.buffer.write(out)


if __name__ == "__main__":
    main()
