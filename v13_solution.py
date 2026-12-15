import sys
from itertools import islice, repeat
from operator import rshift


def _single_block_min(xs: list[int], n: int, k_max: int, cache: dict[int, int]) -> int:
    def cost(k: int) -> int:
        v = cache.get(k)
        if v is None:
            v = sum(xs) if k == 0 else sum(map(rshift, xs, repeat(k))) + k * n
            cache[k] = v
        return v

    lo, hi = 0, k_max
    while lo < hi:
        mid = (lo + hi) >> 1
        if cost(mid) <= cost(mid + 1):
            hi = mid
        else:
            lo = mid + 1
    return cost(lo)


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return

    n = int(data[0])
    p = int(data[1])
    xs = list(map(int, islice(data, 2, n + 2)))

    if p == 0:
        print(sum(map(int.bit_length, xs)) + n)
        return

    mx = max(xs)
    if mx == 0:
        print(p + n)
        return
    if mx == 1:
        print(p + n + sum(xs))
        return

    k_max = min(20, mx.bit_length() - 1)

    # Hurtigspor når én blokk er garantert optimal
    if p >= k_max * n:
        print(_single_block_min(xs, n, k_max, {}) + p + n)
        return

    if p >= 64:
        s0 = sum(xs)
        k0 = max(0, (s0 // n).bit_length() - 1)
        cache = {0: s0}
        c_k0 = s0 if k0 == 0 else sum(map(rshift, xs, repeat(k0))) + k0 * n
        cache[k0] = c_k0
        if c_k0 - sum(map(int.bit_length, xs)) <= p:
            print(_single_block_min(xs, n, k_max, cache) + p + n)
            return

    # Bygg intervallbøtter med eksakt beskjæring av døde tilstander og konstante skift
    inf = 1 << 60
    starts = [
        e for e in (0, 1, 4, 16, 64, 256, 1024, 4096, 16384, 65536, 262144, 524288)
        if e <= mx
    ]
    buckets: list[tuple[int, int, tuple[int | None, ...]]] = []
    for i, lo in enumerate(starts):
        hi = starts[i + 1] - 1 if i + 1 < len(starts) else mx
        thr = 2 * p + hi.bit_length()
        sig: list[int | None] = []
        for k in range(k_max + 1):
            lo_s = lo >> k
            if lo_s + k >= thr or k >= thr:
                sig.append(None)  # Garantert >= m_ny (død)
            elif lo_s == (hi >> k):
                sig.append(lo_s + k)  # Konstant kostnad i hele intervallet
            else:
                sig.append(-1)  # Krever bit-skift
        sig_t = tuple(sig)
        if buckets and buckets[-1][2] == sig_t:
            buckets[-1] = (buckets[-1][0], hi, sig_t)
        else:
            buckets.append((lo, hi, sig_t))

    def emit_bucket(sig_t: tuple[int | None, ...], indent: int) -> list[str]:
        pad = " " * indent
        dead: list[str] = []
        alive: list[str] = []
        out: list[str] = []
        for k, mode in enumerate(sig_t):
            if mode is None:
                dead.append(f"d{k}")
            else:
                alive.append(f"d{k}")
                if mode == 0:
                    out.append(f"{pad}if d{k} > m: d{k} = m")
                elif mode > 0:
                    out.append(f"{pad}d{k} = (m if d{k} > m else d{k}) + {mode}")
                elif k == 0:
                    out.append(f"{pad}d0 = (m if d0 > m else d0) + x")
                else:
                    out.append(f"{pad}d{k} = (m if d{k} > m else d{k}) + ((x >> {k}) + {k})")
        if dead:
            out.append(f"{pad}{' = '.join(dead)} = {inf}")
        if len(alive) == 1:
            out.append(f"{pad}m = {alive[0]} + p")
        elif len(alive) == 2:
            a, b = alive
            out.append(f"{pad}m = ({a} if {a} < {b} else {b}) + p")
        else:
            out.append(f"{pad}m = _min({', '.join(alive)}) + p")
        return out

    def emit_tree(b_list: list[tuple[int, int, tuple[int | None, ...]]], indent: int) -> list[str]:
        if len(b_list) == 1:
            return emit_bucket(b_list[0][2], indent)
        mid = len(b_list) >> 1
        pad = " " * indent
        out = [f"{pad}if x >= {b_list[mid][0]}:"]
        out.extend(emit_tree(b_list[mid:], indent + 4))
        out.append(f"{pad}else:")
        out.extend(emit_tree(b_list[:mid], indent + 4))
        return out

    init_vars = " = ".join(f"d{k}" for k in range(k_max + 1))
    code = [
        "def _dp(xs, p):",
        "    _min = min",
        f"    {init_vars} = p",
        "    m = p",
        "    for x in xs:",
    ]
    code.extend(emit_tree(buckets, 8))
    code.append("    return m - p")

    ns: dict[str, object] = {}
    exec("\n".join(code), ns)
    print(ns["_dp"](xs, p) + n)


if __name__ == "__main__":
    solve()
