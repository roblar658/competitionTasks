import sys
import numpy as np

MOD = np.uint64(998244353)


def main() -> None:
    arr = np.fromstring(sys.stdin.read(), dtype=np.uint64, sep=" ")
    if arr.size == 0:
        return
    n = int(arr[0])
    m = 1 << n
    f = arr[1 : 1 + m]
    g = arr[1 + m : 1 + 2 * m]

    if n == 1:
        h0 = int((f[0] * g[0]) % MOD)
        h1 = int((f[0] * g[1] + f[1] * g[0]) % MOD)
        print(h0, h1)
        return

    # Popcount table via DP
    pc = np.zeros(m, dtype=np.int32)
    for b in range(n):
        step = 1 << b
        pc[step : step << 1] = pc[:step] + 1

    f0, g0 = f[0], g[0]
    h = np.zeros(m, dtype=np.uint64)
    h[0] = (f0 * g0) % MOD
    b1 = pc == 1
    h[b1] = (f0 * g[b1] + f[b1] * g0) % MOD
    # Full mask: dot product of f and g[::-1] mod MOD (split to avoid u64 overflow)
    h[m - 1] = int(np.sum((f * g[::-1]) % MOD) % MOD)

    if n == 2:
        sys.stdout.write(" ".join(map(str, h.tolist())) + "\n")
        return

    # Ranked arrays for k = 1 .. n - 2
    r_cnt = n - 2
    f_hat = np.zeros((r_cnt, m), dtype=np.uint64)
    g_hat = np.zeros((r_cnt, m), dtype=np.uint64)
    for k in range(1, n - 1):
        idx = pc == k
        f_hat[k - 1, idx] = f[idx]
        g_hat[k - 1, idx] = g[idx]

    # Vectorized SOS Zeta across ALL ranks simultaneously!
    for bit in range(n):
        step = 1 << bit
        fv = f_hat.reshape(r_cnt, -1, 2, step)
        fv[:, :, 1, :] += fv[:, :, 0, :]
        gv = g_hat.reshape(r_cnt, -1, 2, step)
        gv[:, :, 1, :] += gv[:, :, 0, :]
    f_hat %= MOD
    g_hat %= MOD

    # Pointwise rank convolution for k = 2 .. n - 1 (at most 13 products -> fits in uint64 without mod!)
    h_hat = np.zeros((n - 2, m), dtype=np.uint64)
    for k in range(2, n):
        acc = np.zeros(m, dtype=np.uint64)
        for i in range(1, k):
            acc += f_hat[i - 1] * g_hat[k - i - 1]
        h_hat[k - 2] = acc % MOD

    # Vectorized SOS Mobius across ALL ranks simultaneously (in int64!)
    h_signed = h_hat.astype(np.int64)
    for bit in range(n):
        step = 1 << bit
        hv = h_signed.reshape(n - 2, -1, 2, step)
        hv[:, :, 1, :] -= hv[:, :, 0, :]

    mod_i = np.int64(998244353)
    for k in range(2, n):
        idx = pc == k
        vals = h_signed[k - 2, idx] % mod_i
        h[idx] = (vals.astype(np.uint64) + f0 * g[idx] + f[idx] * g0) % MOD

    sys.stdout.write(" ".join(map(str, h.tolist())) + "\n")


if __name__ == "__main__":
    main()
