import sys
from array import array
from collections import Counter
from math import log2

def solve():
    sb = sys.stdin.read().strip().encode("ascii")
    n = len(sb)

    # C-level unigram count via bytes.count
    cnt = [sb.count(c) for c in range(65, 91)]
    log_n = log2(n)
    h0 = log_n - sum(c * log2(c) for c in cnt if c) / n

    # Zero-tuple C-speed bigram count via 16-bit array('H') on even & odd offsets!
    even_len = n & ~1
    odd_len = (n - 1) & ~1
    pair_cnt = Counter(array("H", sb[:even_len]))
    if odd_len:
        pair_cnt.update(array("H", sb[1:1 + odd_len]))

    last_c = sb[-1] - 65
    row = [cnt[i] - (1 if i == last_c else 0) for i in range(26)]
    # H1 = (sum_a row[a]*log2(row[a]) - sum_{a,b} pair[a,b]*log2(pair[a,b])) / (n - 1)
    # Wait: verify! -sum (c/m) log2(c / r_a) = (1/m) * (sum_a r_a log2(r_a) - sum c log2(c))!
    # Because sum_b c_{a,b} = r_a!
    sum_r = sum(r * log2(r) for r in row if r)
    sum_p = sum(c * log2(c) for c in pair_cnt.values())
    h1 = (sum_r - sum_p) / (n - 1)

    sys.stdout.write(f"{round(1000.0 * h0)} {round(1000.0 * h1)} {round(1000.0 * (h0 - h1))}\n")

if __name__ == "__main__":
    solve()
