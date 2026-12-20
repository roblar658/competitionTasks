import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    chars = [chr(i) for i in range(128)]
    d = {}
    d_get = d.get
    curr = 0
    nxt_id = 1
    out = []
    out_append = out.append

    for b in s:
        key = (curr << 7) | b
        v = d_get(key)
        if v is not None:
            curr = v
        else:
            out_append(f"{curr} {chars[b]}")
            d[key] = nxt_id
            nxt_id += 1
            curr = 0

    if curr:
        out_append(f"{curr} -")

    sys.stdout.write(f"{len(out)}\n" + "\n".join(out) + "\n")


if __name__ == "__main__":
    main()
