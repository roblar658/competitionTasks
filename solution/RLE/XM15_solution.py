import sys

def solve():
    data = sys.stdin.read().split()
    b_len = int(data[0])
    enc = bytes(map(int, data[1:1 + b_len]))

    out = bytearray()
    extend = out.extend
    i = 0
    while i < b_len:
        b = enc[i]
        i += 1
        if b <= 127:
            cnt = b + 1
            extend(enc[i:i + cnt])
            i += cnt
        elif b >= 129:
            extend(enc[i:i + 1] * (257 - b))
            i += 1

    S = [str(v) for v in range(256)]
    sys.stdout.write(f"{len(out)}\n{' '.join(map(S.__getitem__, out))}\n")

if __name__ == "__main__":
    solve()
