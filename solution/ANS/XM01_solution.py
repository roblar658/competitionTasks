import sys

def solve():
    data = sys.stdin.read().split()
    L = int(data[0])
    K = int(data[1])

    syms = [None] * K
    freqs = [0] * K
    p = 2
    for i in range(K):
        syms[i] = data[p]
        freqs[i] = int(data[p + 1])
        p += 2
    msg = data[p].encode("ascii")

    step = (L >> 1) + (L >> 3) + 3
    mask = L - 1
    table = [0] * L
    sym_slots = [[] for _ in range(K)]
    pos = 0
    for s in range(K):
        f = freqs[s]
        for _ in range(f):
            table[pos] = s
            pos = (pos + step) & mask
    for slot, s in enumerate(table):
        sym_slots[s].append(slot)

    log_l = L.bit_length() - 1
    # Collet O(L) FSE tables indexed directly by ASCII byte
    split_a = [0] * 128
    nb_hi_a = [0] * 128
    nb_lo_a = [0] * 128
    f_a = [0] * 128
    slots_a = [None] * 128
    for s in range(K):
        o = ord(syms[s])
        f = freqs[s]
        p_bit = f.bit_length() - 1
        nb_hi = log_l - p_bit
        split_a[o] = f << nb_hi
        nb_hi_a[o] = nb_hi
        nb_lo_a[o] = nb_hi - 1
        f_a[o] = f
        slots_a[o] = sym_slots[s]

    # Precomputed suffix bitstrings for each nb_bits and value
    b_fmt = [[""]] + [[format(v, f"0{nb}b") for v in range(1 << nb)] for nb in range(1, log_l + 1)]
    masks = [(1 << nb) - 1 for nb in range(log_l + 1)]

    state = 0
    out_bits = []
    append = out_bits.append
    for b in msg:
        full = L + state
        if full >= split_a[b]:
            nb = nb_hi_a[b]
        else:
            nb = nb_lo_a[b]
        if nb:
            append(b_fmt[nb][full & masks[nb]])
        state = slots_a[b][(full >> nb) - f_a[b]]

    bit_str = "".join(out_bits)
    spread = "".join(syms[s] for s in table[:64])
    sys.stdout.write(f"{state} {len(bit_str)}\n{spread}\n{bit_str if bit_str else '-'}\n")

if __name__ == "__main__":
    solve()
