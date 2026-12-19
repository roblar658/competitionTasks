import sys


def solve() -> None:
    s = sys.stdin.buffer.read().strip()
    if not s:
        return

    raw5 = [b""] * 123
    for i in range(26):
        raw5[97 + i] = f"{i:05b}".encode()

    # Kun oppover-pekere + blokk-leder per vekt (O(1) per tre-nivå, ingen indre søkeløkke)
    parent = [-1] * 53
    bit_byte = [0] * 53  # 48 = '0' (venstre), 49 = '1' (høyre)
    weight = [0] * 53
    num = [0] * 53
    node_at = [0] * 53
    leaf = [-1] * 123
    head = [-1] * (len(s) + 2)

    num[0] = 52
    node_at[52] = 0
    head[0] = 52
    nyt = 0
    n_nodes = 1

    # Null-allokering sti-buffer via forhåndsslicede memoryviews (maks dybde = 26)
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

            # old_nyt har unik vekt 0 -> bytter aldri, går direkte til vekt 1
            weight[old_nyt] = 1
            head[0] = k - 2
            if head[1] == -1:
                head[1] = k

            nyt = new_nyt
            u = parent[old_nyt]

        while u != -1:
            wu = weight[u]
            wn = wu + 1
            h = head[wu]
            v = node_at[h]
            pu = parent[u]

            if v == u:
                weight[u] = wn
                hm1 = h - 1
                head[wu] = hm1 if weight[node_at[hm1]] == wu else -1
                if head[wn] == -1:
                    head[wn] = h
                u = pu
            elif v != pu:
                nu = num[u]
                pv = parent[v]
                parent[u] = pv
                parent[v] = pu
                bit_byte[u], bit_byte[v] = bit_byte[v], bit_byte[u]
                num[u] = h
                num[v] = nu
                node_at[h] = u
                node_at[nu] = v

                weight[u] = wn
                head[wu] = h - 1
                if head[wn] == -1:
                    head[wn] = h
                u = pv
            else:
                # v == pu: u er NYTs søsken og pu er blokk-leder -> inkrementer begge samtidig
                weight[u] = wn
                weight[pu] = wn
                head[wu] = -1
                if head[wn] == -1:
                    head[wn] = h
                u = parent[pu]

    write = sys.stdout.buffer.write
    write(f"{len(out)}\n".encode())
    write(out)
    write(b"\n")


if __name__ == "__main__":
    solve()
