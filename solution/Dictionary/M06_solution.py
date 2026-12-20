import sys


def main() -> None:
    s = sys.stdin.buffer.read().strip()
    trie = [{} for _ in range(128)]
    trie_append = trie.append
    next_code = 128
    code = s[0]
    node = trie[code]
    out = []
    out_append = out.append

    for b in s[1:]:
        nxt = node.get(b)
        if nxt is not None:
            code = nxt
            node = trie[code]
        else:
            out_append(code)
            node[b] = next_code
            trie_append({})
            next_code += 1
            code = b
            node = trie[b]

    out_append(code)
    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    main()
