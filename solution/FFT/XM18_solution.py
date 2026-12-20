import sys

MOD = 998244353
G = 3
IMAG = pow(G, (MOD - 1) >> 2, MOD)       # 911660635
INV_IMAG = pow(IMAG, MOD - 2, MOD)       # 86583718

def ntt_dif_r4(a):
    n = len(a)
    P = MOD
    img = IMAG
    length = n
    while length >= 4:
        q = length >> 2
        w1 = pow(G, (P - 1) // length, P)
        w2 = (w1 * w1) % P
        w3 = (w2 * w1) % P
        tw1 = [1] * q
        tw2 = [1] * q
        tw3 = [1] * q
        for j in range(1, q):
            tw1[j] = (tw1[j - 1] * w1) % P
            tw2[j] = (tw2[j - 1] * w2) % P
            tw3[j] = (tw3[j - 1] * w3) % P
        q2 = q << 1
        q3 = q + q2
        for i in range(0, n, length):
            for j in range(q):
                i0 = i + j
                i1 = i0 + q
                i2 = i0 + q2
                i3 = i0 + q3
                a0 = a[i0]
                a1 = a[i1]
                a2 = a[i2]
                a3 = a[i3]
                t0 = a0 + a2
                if t0 >= P:
                    t0 -= P
                t1 = a0 - a2
                if t1 < 0:
                    t1 += P
                t2 = a1 + a3
                if t2 >= P:
                    t2 -= P
                t3 = ((a1 - a3) * img) % P
                a[i0] = (t0 + t2) % P
                a[i1] = ((t0 - t2) * tw2[j]) % P
                a[i2] = ((t1 + t3) * tw1[j]) % P
                a[i3] = ((t1 - t3) * tw3[j]) % P
        length = q
    if length == 2:
        for i in range(0, n, 2):
            u = a[i]
            v = a[i + 1]
            a[i] = (u + v) % P
            a[i + 1] = (u - v) % P

def intt_dit_r4(a):
    n = len(a)
    P = MOD
    iimg = INV_IMAG
    # Match exact reverse order of stages in ntt_dif_r4
    stages = []
    length = n
    while length >= 4:
        stages.append(length)
        length >>= 2
    if length == 2:
        for i in range(0, n, 2):
            u = a[i]
            v = a[i + 1]
            a[i] = (u + v) % P
            a[i + 1] = (u - v) % P
    for length in reversed(stages):
        q = length >> 2
        w1 = pow(G, P - 1 - (P - 1) // length, P)
        w2 = (w1 * w1) % P
        w3 = (w2 * w1) % P
        tw1 = [1] * q
        tw2 = [1] * q
        tw3 = [1] * q
        for j in range(1, q):
            tw1[j] = (tw1[j - 1] * w1) % P
            tw2[j] = (tw2[j - 1] * w2) % P
            tw3[j] = (tw3[j - 1] * w3) % P
        q2 = q << 1
        q3 = q + q2
        for i in range(0, n, length):
            for j in range(q):
                i0 = i + j
                i1 = i0 + q
                i2 = i0 + q2
                i3 = i0 + q3
                a0 = a[i0]
                a1 = (a[i1] * tw2[j]) % P
                a2 = (a[i2] * tw1[j]) % P
                a3 = (a[i3] * tw3[j]) % P
                t0 = a0 + a1
                if t0 >= P:
                    t0 -= P
                t1 = a0 - a1
                if t1 < 0:
                    t1 += P
                t2 = a2 + a3
                if t2 >= P:
                    t2 -= P
                t3 = ((a2 - a3) * iimg) % P
                a[i0] = (t0 + t2) % P
                a[i1] = (t1 + t3) % P
                a[i2] = (t0 - t2) % P
                a[i3] = (t1 - t3) % P
    inv_n = pow(n, P - 2, P)
    for i in range(n):
        a[i] = (a[i] * inv_n) % P

def solve():
    data = sys.stdin.read().split()
    n = int(data[0])
    P = MOD
    a = list(map(int, data[1:1 + n]))
    b = list(map(int, data[1 + n:1 + 2 * n]))
    ntt_dif_r4(a)
    ntt_dif_r4(b)
    for i in range(n):
        a[i] = (a[i] * b[i]) % P
    intt_dit_r4(a)
    sys.stdout.write(" ".join(map(str, a)) + "\n")

if __name__ == "__main__":
    solve()
