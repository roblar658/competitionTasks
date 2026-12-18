import sys


def main() -> None:
    raw = sys.stdin.buffer.read().split()
    if not raw:
        return

    n = int(raw[0])
    levels = int(raw[1])
    a = list(map(int, raw[2 : 2 + n]))
    out = [0] * n
    m = n

    for _ in range(levels):
        half = m >> 1
        if m > 4:
            # Prolog: i = 0
            s0, d0, s_cur = a[0], a[1], a[2]
            d1_prev = d0 + ((32768 - 103949 * (s0 + s_cur)) >> 16)
            s1_prev = s0 + ((1024 - 217 * d1_prev) >> 11)

            # i = 1 (skriver indeks 0)
            s_next = a[4]
            d1 = a[3] + ((32768 - 103949 * (s_cur + s_next)) >> 16)
            s1 = s_cur + ((2048 - 217 * (d1_prev + d1)) >> 12)
            d2_prev = d1_prev + ((28931 * (s1_prev + s1) + 16384) >> 15)
            s2 = s1_prev + ((14533 * d2_prev + 8192) >> 14)

            a[0] = (26637 * s2 + 16384) >> 15
            out[half] = (80621 * d2_prev + 32768) >> 16

            s_cur = s_next
            d1_prev = d1
            s1_prev = s1
            k = 1
            dk = half + 1

            # 2x utrullet ping-pong-løkke: null append-kall, null islice, 1 variabelkopi per 2 elementer
            it = iter(a[5 : m - 1])
            for dA, sA, dB, sB in zip(it, it, it, it):
                d1A = dA + ((32768 - 103949 * (s_cur + sA)) >> 16)
                s1A = s_cur + ((2048 - 217 * (d1_prev + d1A)) >> 12)
                d2A = d1_prev + ((28931 * (s1_prev + s1A) + 16384) >> 15)
                s2A = s1_prev + ((14533 * (d2_prev + d2A) + 16384) >> 15)
                a[k] = (26637 * s2A + 16384) >> 15
                out[dk] = (80621 * d2A + 32768) >> 16

                d1_prev = dB + ((32768 - 103949 * (sA + sB)) >> 16)
                s1_prev = sA + ((2048 - 217 * (d1A + d1_prev)) >> 12)
                d2_prev = d1A + ((28931 * (s1A + s1_prev) + 16384) >> 15)
                s2B = s1A + ((14533 * (d2A + d2_prev) + 16384) >> 15)
                a[k + 1] = (26637 * s2B + 16384) >> 15
                out[dk + 1] = (80621 * d2_prev + 32768) >> 16

                s_cur = sB
                k += 2
                dk += 2

            # Eventuelt siste par før epilogen (når half er partall)
            if not (half & 1):
                dA = a[m - 3]
                sA = a[m - 2]
                d1A = dA + ((32768 - 103949 * (s_cur + sA)) >> 16)
                s1A = s_cur + ((2048 - 217 * (d1_prev + d1A)) >> 12)
                d2A = d1_prev + ((28931 * (s1_prev + s1A) + 16384) >> 15)
                s2A = s1_prev + ((14533 * (d2_prev + d2A) + 16384) >> 15)
                a[k] = (26637 * s2A + 16384) >> 15
                out[dk] = (80621 * d2A + 32768) >> 16
                s_cur = sA
                d1_prev = d1A
                s1_prev = s1A
                d2_prev = d2A
                k += 1
                dk += 1

            # Epilog: i = half - 1 (skriver indeks half - 2 og half - 1)
            d1 = a[m - 1] + ((16384 - 103949 * s_cur) >> 15)
            s1 = s_cur + ((2048 - 217 * (d1_prev + d1)) >> 12)
            d2 = d1_prev + ((28931 * (s1_prev + s1) + 16384) >> 15)
            s2 = s1_prev + ((14533 * (d2_prev + d2) + 16384) >> 15)
            a[k] = (26637 * s2 + 16384) >> 15
            out[dk] = (80621 * d2 + 32768) >> 16

            d2_last = d1 + ((28931 * s1 + 8192) >> 14)
            s2_last = s1 + ((14533 * (d2 + d2_last) + 16384) >> 15)
            a[k + 1] = (26637 * s2_last + 16384) >> 15
            out[dk + 1] = (80621 * d2_last + 32768) >> 16
        elif m == 4:
            s0, d0, s1_in, d1_in = a[0], a[1], a[2], a[3]
            d1_0 = d0 + ((32768 - 103949 * (s0 + s1_in)) >> 16)
            d1_1 = d1_in + ((16384 - 103949 * s1_in) >> 15)
            s1_0 = s0 + ((1024 - 217 * d1_0) >> 11)
            s1_1 = s1_in + ((2048 - 217 * (d1_0 + d1_1)) >> 12)
            d2_0 = d1_0 + ((28931 * (s1_0 + s1_1) + 16384) >> 15)
            d2_1 = d1_1 + ((28931 * s1_1 + 8192) >> 14)
            s2_0 = s1_0 + ((14533 * d2_0 + 8192) >> 14)
            s2_1 = s1_1 + ((14533 * (d2_0 + d2_1) + 16384) >> 15)
            a[0] = (26637 * s2_0 + 16384) >> 15
            a[1] = (26637 * s2_1 + 16384) >> 15
            out[2] = (80621 * d2_0 + 32768) >> 16
            out[3] = (80621 * d2_1 + 32768) >> 16
        else:
            s0, d0 = a[0], a[1]
            d1 = d0 + ((16384 - 103949 * s0) >> 15)
            s1 = s0 + ((1024 - 217 * d1) >> 11)
            d2 = d1 + ((28931 * s1 + 8192) >> 14)
            s2 = s1 + ((14533 * d2 + 8192) >> 14)
            a[0] = (26637 * s2 + 16384) >> 15
            out[1] = (80621 * d2 + 32768) >> 16
        m = half

    out[:m] = a[:m]
    sys.stdout.write(" ".join(map(str, out)) + "\n")


if __name__ == "__main__":
    main()
