import sys


def solve() -> None:
    lines = sys.stdin.buffer.read().splitlines()
    if not lines:
        return
    d = int(lines[0])
    children: list[dict[int, int]] = [{}]
    toks: list[bytes | None] = [None]
    for idx in range(1, d + 1):
        w = lines[idx].strip()
        u = 0
        for b in w:
            ch_map = children[u]
            nxt = ch_map.get(b)
            if nxt is None:
                nxt = len(children)
                ch_map[b] = nxt
                children.append({})
                toks.append(None)
            u = nxt
        toks[u] = f"[{idx}]".encode()

    s = lines[d + 1].strip()
    n = len(s)
    out = []
    append = out.append
    subs = 0
    i = 0
    root = children[0]
    while i < n:
        u = root.get(s[i])
        if u is None:
            j = i + 1
            while j < n and s[j] not in root:
                j += 1
            append(s[i:j])
            i = j
            continue
        best_tok = toks[u]
        best_end = i + 1 if best_tok is not None else -1
        j = i + 1
        while j < n:
            u = children[u].get(s[j])
            if u is None:
                break
            j += 1
            t = toks[u]
            if t is not None:
                best_tok = t
                best_end = j
        if best_end != -1:
            append(best_tok)
            subs += 1
            i = best_end
        else:
            append(s[i:i + 1])
            i += 1

    sys.stdout.buffer.write(f"{subs}\n".encode() + b"".join(out) + b"\n")


if __name__ == "__main__":
    solve()
