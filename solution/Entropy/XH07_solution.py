import math
import sys


def solve() -> None:
    data = sys.stdin.buffer.read().split()
    if not data:
        return
    d = int(data[0])
    s = data[1]

    leaf_n = 1 << d
    d1 = d - 1
    cnt0 = [0] * (leaf_n << 1)
    cnt1 = [0] * (leaf_n << 1)

    # Reverse rolling context: MSB is S[t-1], LSB is S[t-D]
    ctx = leaf_n
    hi_bit = 1 << d1
    for ch in s:
        if ch == 48:
            cnt0[ctx] += 1
            ctx = leaf_n | ((ctx - leaf_n) >> 1)
        else:
            cnt1[ctx] += 1
            ctx = leaf_n | ((ctx - leaf_n) >> 1) | hi_bit

    lgamma = math.lgamma
    exp = math.exp
    log1p = math.log1p
    ln_pi = math.log(math.pi)
    ln_half = math.log(0.5)

    ln_pw = [0.0] * (leaf_n << 1)

    # Leaves
    for u in range(leaf_n, leaf_n << 1):
        a = cnt0[u]
        b = cnt1[u]
        if a or b:
            ln_pw[u] = lgamma(a + 0.5) + lgamma(b + 0.5) - lgamma(a + b + 1.0) - ln_pi

    # Internal nodes bottom-up
    for u in range(leaf_n - 1, 0, -1):
        l = u << 1
        r = l | 1
        a = cnt0[l] + cnt0[r]
        b = cnt1[l] + cnt1[r]
        if a or b:
            cnt0[u] = a
            cnt1[u] = b
            pe = lgamma(a + 0.5) + lgamma(b + 0.5) - lgamma(a + b + 1.0) - ln_pi
            ch_sum = ln_pw[l] + ln_pw[r]
            if pe >= ch_sum:
                ln_pw[u] = ln_half + pe + log1p(exp(ch_sum - pe))
            else:
                ln_pw[u] = ln_half + ch_sum + log1p(exp(pe - ch_sum))

    mbits = round(-1000.0 * ln_pw[1] / math.log(2.0))
    sys.stdout.write(f"{mbits}\n")


if __name__ == "__main__":
    solve()
