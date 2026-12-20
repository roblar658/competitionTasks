import struct
import sys

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    m = int(data[1])
    half = 1 << 63
    x = map(half.__add__, map(int, data[2:2 + n]))
    h = map(half.__add__, map(int, data[2 + n:]))
    xb = struct.pack(f"<{n}Q", *x)
    hb = struct.pack(f"<{m}Q", *h)
    half_byte = b"\x00\x00\x00\x00\x00\x00\x00\x80"
    xi = int.from_bytes(xb, "little") - int.from_bytes(half_byte * n, "little")
    hi = int.from_bytes(hb, "little") - int.from_bytes(half_byte * m, "little")
    out_len = n + m - 1
    p = xi * hi + int.from_bytes(half_byte * out_len, "little")
    vals = struct.unpack(f"<{out_len}Q", p.to_bytes(out_len * 8, "little"))
    y = map(half.__rsub__, vals)
    sys.stdout.write(" ".join(map(str, y)) + "\n")

if __name__ == "__main__":
    main()
