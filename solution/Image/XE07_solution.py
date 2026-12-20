import sys


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    if not lines:
        return
    mode = lines[0].strip()
    payload = lines[1].strip()
    if mode == b"ENC":
        parts = payload.replace(b"01", b"0 1").replace(b"10", b"1 0").split()
        prefix = "0 " if payload[0] == 49 else ""
        sys.stdout.write(prefix + " ".join(map(str, map(len, parts))) + "\n")
    else:
        vals = list(map(int, payload.split()))
        out = [b""] * len(vals)
        out[0::2] = map(b"0".__mul__, vals[0::2])
        out[1::2] = map(b"1".__mul__, vals[1::2])
        sys.stdout.buffer.write(b"".join(out) + b"\n")


if __name__ == "__main__":
    solve()
