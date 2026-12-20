import sys


def main() -> None:
    it = iter(sys.stdin.buffer.read().split())
    next(it)
    lut = {str(k).encode("ascii"): b"1" * k + b"0" for k in range(64)}
    get = lut.get
    out = [get(t) or (b"1" * int(t) + b"0") for t in it]
    sys.stdout.buffer.write(b"".join(out) + b"\n")


if __name__ == "__main__":
    main()
