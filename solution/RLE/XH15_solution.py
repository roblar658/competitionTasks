import sys


def solve() -> None:
    tokens = sys.stdin.buffer.read().split()
    if not tokens:
        return
    ra = int(tokens[0])
    rb = int(tokens[1])

    # Parse and merge adjacent identical runs if any
    runs_a = []
    idx = 2
    for _ in range(ra):
        ch = tokens[idx][0] - 65
        cnt = int(tokens[idx + 1])
        idx += 2
        if runs_a and runs_a[-1][0] == ch:
            runs_a[-1] = (ch, runs_a[-1][1] + cnt)
        else:
            runs_a.append((ch, cnt))

    runs_b = []
    for _ in range(rb):
        ch = tokens[idx][0] - 65
        cnt = int(tokens[idx + 1])
        idx += 2
        if runs_b and runs_b[-1][0] == ch:
            runs_b[-1] = (ch, runs_b[-1][1] + cnt)
        else:
            runs_b.append((ch, cnt))

    n = len(runs_a)
    m = len(runs_b)

    # Ensure smaller dimension is outer or keep n x m; precompute per-char run lists for B
    b_ch = [r[0] for r in runs_b]
    b_pos = [[] for _ in range(26)]
    b_cnt = [[] for _ in range(26)]
    b_pref = [0] * (m + 1)
    b_tot = [0] * 26
    b_occ_idx = [0] * (m + 1)

    for j in range(1, m + 1):
        c, cnt = runs_b[j - 1]
        b_occ_idx[j] = len(b_pos[c])
        b_pos[c].append(j - 1)
        b_cnt[c].append(cnt)
        t = b_tot[c] + cnt
        b_tot[c] = t
        b_pref[j] = t

    dp = [[0] * (m + 1) for _ in range(n + 1)]
    a_rows = [[] for _ in range(26)]
    a_cnt = [[] for _ in range(26)]
    a_tot = [0] * 26

    for i in range(1, n + 1):
        c, cnt_a = runs_a[i - 1]
        row_prev = dp[i - 1]
        row_cur = dp[i]

        rows_c = a_rows[c]
        cnts_a = a_cnt[c]
        rows_c.append(row_prev)
        cnts_a.append(cnt_a)
        tot_a = a_tot[c] + cnt_a
        a_tot[c] = tot_a

        pos_b_c = b_pos[c]
        cnts_b = b_cnt[c]
        ka_start = len(rows_c) - 1

        prev_val = 0
        for j in range(1, m + 1):
            up = row_prev[j]
            best = up if up > prev_val else prev_val

            if b_ch[j - 1] == c:
                kb = b_occ_idx[j]
                ka = ka_start
                ca = cnt_a
                cb = cnts_b[kb]
                tb = b_pref[j]
                cap = tot_a if tot_a < tb else tb

                # Monotonic two-pointer forced-path walk (O(R_A + R_B) per matching cell)
                while True:
                    d_pq = rows_c[ka][pos_b_c[kb]]
                    if ca < cb:
                        val = d_pq + ca
                        if val > best:
                            best = val
                        if d_pq + cap <= best:
                            break
                        ka -= 1
                        if ka < 0:
                            break
                        ca += cnts_a[ka]
                    elif cb < ca:
                        val = d_pq + cb
                        if val > best:
                            best = val
                        if d_pq + cap <= best:
                            break
                        kb -= 1
                        if kb < 0:
                            break
                        cb += cnts_b[kb]
                    else:
                        val = d_pq + ca
                        if val > best:
                            best = val
                        if d_pq + cap <= best:
                            break
                        ka -= 1
                        kb -= 1
                        if ka < 0 or kb < 0:
                            break
                        ca += cnts_a[ka]
                        cb += cnts_b[kb]

            row_cur[j] = best
            prev_val = best

    sys.stdout.write(f"{dp[n][m]}\n")


if __name__ == "__main__":
    solve()
