import sys
import numpy as np
from numpy.lib.stride_tricks import sliding_window_view


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return

    W = int(data[0])
    L = int(data[1])
    S = data[2]
    S_str = S.decode("ascii")
    N = len(S)

    arr = np.frombuffer(S, dtype=np.uint8)
    padded = np.zeros(N + L, dtype=np.uint8)
    padded[:N] = arr
    windows = sliding_window_view(padded, L)

    flatnonzero = np.flatnonzero
    tokens: list[str] = []
    append = tokens.append
    pos = 0

    while pos < N:
        start = pos - W if pos > W else 0
        rem = N - pos
        max_len = L if L < rem else rem

        rel = flatnonzero(arr[start:pos] == arr[pos])
        if rel.size == 0:
            best_len = 0
        elif max_len == 1:
            best_len = 1
            best_offset = int(pos - (start + rel[-1]))
        else:
            s_cands = start + rel
            m = max_len - 1
            neq = windows[s_cands, 1:max_len] != arr[pos + 1 : pos + max_len]

            extra = neq.argmax(axis=1)
            extra[(~neq[:, 0]) & (extra == 0)] = m

            rev = extra[::-1]
            idx = int(rev.argmax())
            best_len = int(rev[idx]) + 1
            best_offset = int(pos - s_cands[s_cands.size - 1 - idx])

        if best_len == 0:
            append(f"0 0 {S_str[pos]}")
            pos += 1
        elif pos + best_len < N:
            append(f"{best_offset} {best_len} {S_str[pos + best_len]}")
            pos += best_len + 1
        else:
            append(f"{best_offset} {best_len} -")
            break

    sys.stdout.write(f"{len(tokens)}\n" + "\n".join(tokens) + "\n")


if __name__ == "__main__":
    solve()
