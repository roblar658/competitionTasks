import sys


def solve() -> None:
    s = sys.stdin.buffer.read().strip()
    if not s:
        return

    raw5 = [b""] * 123
    for i in range(26):
        raw5[97 + i] = f"{i:05b}".encode()

    # Upward-only pointers + short upward scan on sorted node_at (no head[] table)
    parent = [-1] * 53
    bit_byte = [0] * 53
    weight = [0] * 53
    num = [0] * 53
    node_at = [0] * 53
    leaf = [-1] * 123

    num[0] = 52
    node_at[52] = 0
    nyt = 0
    n_nodes = 1

    path = bytearray(26)
    mv = memoryview(path)
    mv_slices = tuple(mv[i:] for i in range(27))
    out = bytearray()
    out_extend = out.extend

    for b in s:
        node = leaf[b]
        if node != -1:
            pos = 26
            cur = node
            while cur:
                pos -= 1
                path[pos] = bit_byte[cur]
                cur = parent[cur]
            out_extend(mv_slices[pos])
            u = node
        else:
            pos = 26
            cur = nyt
            while cur:
                pos -= 1
                path[pos] = bit_byte[cur]
                cur = parent[cur]
            out_extend(mv_slices[pos])
            out_extend(raw5[b])

            old_nyt = nyt
            k = num[old_nyt]
            leaf_id = n_nodes
            new_nyt = n_nodes + 1
            n_nodes += 2

            leaf[b] = leaf_id
            parent[leaf_id] = old_nyt
            bit_byte[leaf_id] = 49
            weight[leaf_id] = 1
            num[leaf_id] = k - 1
            node_at[k - 1] = leaf_id

            parent[new_nyt] = old_nyt
            bit_byte[new_nyt] = 48
            num[new_nyt] = k - 2
            node_at[k - 2] = new_nyt

            weight[old_nyt] = 1
            nyt = new_nyt
            u = parent[old_nyt]

        while u != -1:
            if u != 0:
                wu = weight[u]
                nu = num[u]
                pu = parent[u]
                k = nu + 1
                while k < 52 and weight[node_at[k]] == wu:
                    k += 1
                h = k - 1
                if h != nu:
                    v = node_at[h]
                    if v != pu:
                        pv = parent[v]
                        parent[u] = pv
                        parent[v] = pu
                        bit_byte[u], bit_byte[v] = bit_byte[v], bit_byte[u]
                        num[u] = h
                        num[v] = nu
                        node_at[h] = u
                        node_at[nu] = v
                    else:
                        # v == pu: check h - 1 if needed (provably impossible, safe fallback)
                        if h - 1 > nu:
                            h -= 1
                            v = node_at[h]
                            pv = parent[v]
                            parent[u] = pv
                            parent[v] = pu
                            bit_byte[u], bit_byte[v] = bit_byte[v], bit_byte[u]
                            num[u] = h
                            num[v] = nu
                            node_at[h] = u
                            node_at[nu] = v
            weight[u] += 1
            u = parent[u]

    write = sys.stdout.buffer.write
    write(f"{len(out)}\n".encode())
    write(out)
    write(b"\n")


if __name__ == "__main__":
    solve()
