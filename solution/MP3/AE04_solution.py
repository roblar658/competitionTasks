from collections import Counter
import sys


def exact_threshold(q, s):
    t = int(s * ((q - 0.4054) ** (4.0 / 3.0)))
    lhs = ((10000 * q - 4054) ** 4) * (s ** 3)
    c16 = 10**16
    while t > 0 and c16 * ((t - 1) ** 3) >= lhs:
        t -= 1
    while c16 * (t ** 3) < lhs:
        t += 1
    return t


def main():
    head, body = sys.stdin.buffer.read().split(b"\n", 1)
    n, s = map(int, head.split())
    m = 20 if n > 20 else n

    first = body.lstrip()[:512].split()[:m]
    if len(first) < m:
        first = body.split(None, m)[:m]
    neg = [t[0] == 45 for t in first]

    xs = list(map(int, body.replace(b"-", b"").split()))
    c = s ** -0.75
    t1 = exact_threshold(1, s)
    t16 = exact_threshold(16, s)
    t8191 = exact_threshold(8191, s)

    preview = []
    for i in range(m):
        x = xs[i]
        if x < t1:
            q = 0
        elif x >= t8191:
            q = 8191
        else:
            q = int(c * (x ** 0.75) + 0.4054)
        preview.append(str(-q if neg[i] and q else q))

    freq = Counter(xs)
    sum_q = 0
    cnt_lin = 0
    cnt_clip = 0
    max_q = 0
    _int = int

    for x, cnt in freq.items():
        if x < t1:
            continue
        if x >= t8191:
            sum_q += 8191 * cnt
            cnt_lin += cnt
            cnt_clip += cnt
            max_q = 8191
            continue
        q = _int(c * (x ** 0.75) + 0.4054)
        sum_q += q * cnt
        if x >= t16:
            cnt_lin += cnt
        if q > max_q:
            max_q = q

    sys.stdout.write(
        f"{sum_q} {cnt_lin} {cnt_clip} {max_q}\n{' '.join(preview)}\n"
    )


if __name__ == "__main__":
    main()
