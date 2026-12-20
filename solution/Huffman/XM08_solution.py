import sys

def solve():
    data = sys.stdin.read().split()
    k = int(data[0])
    n = int(data[1])
    active = []
    p = 2
    for _ in range(k):
        ch = data[p]
        ln = int(data[p + 1])
        p += 2
        if ln > 0:
            active.append((ln, ch))
    bitstr = data[p]
    active.sort()

    # Build canonical Huffman trie
    c0 = [0]
    c1 = [0]
    leaf = [""]
    code = 0
    prev_len = 0
    for idx, (ln, ch) in enumerate(active):
        if idx == 0:
            code = 0
        else:
            code = (code + 1) << (ln - prev_len)
        prev_len = ln
        cur = 0
        for b in range(ln - 1, -1, -1):
            bit = (code >> b) & 1
            if bit:
                nxt = c1[cur]
                if not nxt:
                    nxt = len(c0)
                    c1[cur] = nxt
                    c0.append(0)
                    c1.append(0)
                    leaf.append("")
                cur = nxt
            else:
                nxt = c0[cur]
                if not nxt:
                    nxt = len(c0)
                    c0[cur] = nxt
                    c0.append(0)
                    c1.append(0)
                    leaf.append("")
                cur = nxt
        leaf[cur] = ch

    # Compress trie to internal states only (leaf returns immediately to root 0)
    # Identify internal nodes: leaf[u] == ""
    id_map = {}
    int_nodes = []
    for u in range(len(c0)):
        if not leaf[u]:
            id_map[u] = len(int_nodes)
            int_nodes.append(u)
    S = len(int_nodes)

    # 1-bit transition table: -1 denotes invalid branch
    nxt_t = [[-1, -1] for _ in range(S)]
    out_t = [["", ""] for _ in range(S)]
    for si, u in enumerate(int_nodes):
        for bit, chd in ((0, c0[u]), (1, c1[u])):
            if chd:
                if leaf[chd]:
                    nxt_t[si][bit] = 0
                    out_t[si][bit] = leaf[chd]
                else:
                    nxt_t[si][bit] = id_map[chd]

    # Doubling DP: 1 -> 2 -> 4 -> 8 bits!
    width = 2
    for _ in range(3):
        nw = width * width
        nnxt = [[-1] * nw for _ in range(S)]
        nout = [[""] * nw for _ in range(S)]
        for si in range(S):
            ns_row = nxt_t[si]
            os_row = out_t[si]
            dst_n = nnxt[si]
            dst_o = nout[si]
            base = 0
            for a in range(width):
                mid = ns_row[a]
                if mid >= 0:
                    oa = os_row[a]
                    nm = nxt_t[mid]
                    om = out_t[mid]
                    if oa:
                        for b in range(width):
                            if nm[b] >= 0:
                                dst_n[base + b] = nm[b]
                                dst_o[base + b] = oa + om[b]
                    else:
                        for b in range(width):
                            if nm[b] >= 0:
                                dst_n[base + b] = nm[b]
                                dst_o[base + b] = om[b]
                base += width
        nxt_t = nnxt
        out_t = nout
        width = nw

    blen = len(bitstr)
    full_bytes = blen >> 3
    res = []
    append = res.append
    st = 0
    if full_bytes:
        raw = int(bitstr[:full_bytes << 3], 2).to_bytes(full_bytes, "big")
        for b in raw:
            append(out_t[st][b])
            st = nxt_t[st][b]

    # Finish remaining < 8 bits using trie
    u = int_nodes[st]
    for ch_b in bitstr[full_bytes << 3:]:
        u = c1[u] if ch_b == "1" else c0[u]
        if leaf[u]:
            append(leaf[u])
            u = 0

    sys.stdout.write("".join(res) + "\n")

if __name__ == "__main__":
    solve()
