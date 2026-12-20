import sys


def main() -> None:
    tokens = sys.stdin.buffer.read().split()
    q = int(tokens[0])
    pow_tok = {str(i).encode("ascii"): 1 << (60 - i) for i in range(1, 61)}
    val_tok = {str(i).encode("ascii"): i for i in range(1, 61)}
    pow_get = pow_tok.__getitem__
    val_get = val_tok.__getitem__
    t60 = 1 << 60

    idx = 1
    out = []
    out_append = out.append
    for _ in range(q):
        n = int(tokens[idx])
        idx += 1
        sub = tokens[idx : idx + n]
        idx += n
        s60 = sum(map(pow_get, sub))
        if s60 > t60:
            out_append("UMULIG")
        elif s60 == t60:
            out_append("KOMPLETT 0")
        else:
            d = max(map(val_get, sub))
            out_append(f"GYLDIG {(t60 - s60) >> (60 - d)}")

    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
