import sys
from math import sumprod

MOD = 1000000007


def _mul(s1: int, s2: int) -> int:
    t1, fh1, fv1 = (s1 >> 2) & 1, (s1 >> 1) & 1, s1 & 1
    t2, fh2, fv2 = (s2 >> 2) & 1, (s2 >> 1) & 1, s2 & 1
    if t2:
        t1, fh1, fv1 = t1 ^ 1, fv1, fh1
    fh1 ^= fh2
    fv1 ^= fv2
    return (t1 << 2) | (fh1 << 1) | fv1


_MUL8 = [0] * 64
for _a in range(8):
    for _b in range(8):
        _MUL8[(_a << 3) | _b] = _mul(_a, _b) << 3

_KEEP = frozenset(b"HVA92")
_DEL = bytes(b for b in range(256) if b not in _KEEP)
_TRANS = bytearray(range(256))
_TRANS[ord("V")] = 1
_TRANS[ord("H")] = 2
_TRANS[ord("A")] = 4
_TRANS[ord("2")] = 5
_TRANS[ord("9")] = 6
_TRANS_B = bytes(_TRANS)

_OPS5 = (1, 2, 4, 5, 6)
_QUAD = {}
for _a in _OPS5:
    for _b in _OPS5:
        _ab = _mul(_a, _b)
        _p2 = _a | (_b << 8)
        for _c in _OPS5:
            _abc = _mul(_ab, _c)
            _p3 = _p2 | (_c << 16)
            for _d in _OPS5:
                _QUAD[_p3 | (_d << 24)] = _mul(_abc, _d)


def solve() -> None:
    raw = sys.stdin.buffer.read().rstrip()
    nl0 = raw.find(b"\n")
    br, bc, _k = map(int, raw[:nl0].split())
    n_blk = br * bc
    n_blk_lines = n_blk * 8

    last_nl = raw.rfind(b"\n")
    if raw.count(b"\n", nl0 + 1, last_nl) == n_blk_lines - 1:
        blk_bytes = raw[nl0 + 1 : last_nl]
        ops = raw[last_nl + 1 :]
    else:
        lines = raw.splitlines()
        blk_bytes = b" ".join(lines[1 : 1 + n_blk_lines])
        ops = b" ".join(lines[1 + n_blk_lines :])

    r180 = ops.count(49) & 1
    packed = ops.translate(_TRANS_B, _DEL)
    n_ops = len(packed)
    n4 = n_ops & ~3

    s8 = 0
    mul8 = _MUL8
    quad = _QUAD
    mv = memoryview(packed[:n4]).cast("I")
    for q in mv:
        s8 = mul8[s8 | quad[q]]
    for i in range(n4, n_ops):
        s8 = mul8[s8 | packed[i]]
    s = (s8 >> 3) ^ (3 if r180 else 0)

    t = (s >> 2) & 1
    fh = (s >> 1) & 1
    fv = s & 1
    br2, bc2 = (bc, br) if t else (br, bc)

    w64 = [0] * 64
    for u0 in range(8):
        for v0 in range(8):
            u, v = (v0, u0) if t else (u0, v0)
            wt = u * 8 + v + 1
            if (fv * u + fh * v) & 1:
                wt = -wt
            w64[u0 * 8 + v0] = wt

    coeffs = list(map(int, blk_bytes.split()))
    total = 0
    pos = 0
    for r in range(br):
        for c in range(bc):
            r1, c1 = (c, r) if t else (r, c)
            r2 = (br2 - 1 - r1) if fv else r1
            c2 = (bc2 - 1 - c1) if fh else c1
            bw = r2 * bc2 + c2 + 1
            total += bw * sumprod(w64, coeffs[pos : pos + 64])
            pos += 64

    h = total % MOD
    r1_0 = (br2 - 1) if fv else 0
    c1_0 = (bc2 - 1) if fh else 0
    r0, c0 = (c1_0, r1_0) if t else (r1_0, c1_0)
    off0 = (r0 * bc + c0) * 64
    target_blk = coeffs[off0 : off0 + 64]

    out = [f"{br2} {bc2} {h}"]
    for u in range(8):
        fvu = fv * u
        out.append(
            " ".join(
                str(-(target_blk[v * 8 + u] if t else target_blk[u * 8 + v]) if ((fvu + fh * v) & 1) else (target_blk[v * 8 + u] if t else target_blk[u * 8 + v]))
                for v in range(8)
            )
        )
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
