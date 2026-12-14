import sys


def solve() -> None:
    data = sys.stdin.read().split()
    if not data:
        return

    W = int(data[0])
    L = int(data[1])
    S = data[2]
    N = len(S)

    tokens = []
    pos = 0

    while pos < N:
        start = max(0, pos - W)
        max_len = min(L, N - pos)

        best_len = 0
        best_offset = 0
        limit = pos - 1

        while best_len < max_len and limit >= start:
            need = best_len + 1
            s = S.rfind(S[pos : pos + need], start, limit + need)
            if s == -1:
                break

            k = need
            while k < max_len and S[s + k] == S[pos + k]:
                k += 1

            best_len = k
            best_offset = pos - s
            limit = s - 1

        if best_len == 0:
            tokens.append(f"0 0 {S[pos]}")
            pos += 1
        elif pos + best_len < N:
            tokens.append(f"{best_offset} {best_len} {S[pos + best_len]}")
            pos += best_len + 1
        else:
            tokens.append(f"{best_offset} {best_len} -")
            break

    sys.stdout.write(f"{len(tokens)}\n" + "\n".join(tokens) + "\n")


if __name__ == "__main__":
    solve()
