import sys

def solve():
    data = sys.stdin.read().split()
    d = [""]
    d_app = d.append
    out = []
    o_app = out.append

    for idx, ch in zip(map(int, data[1::2]), data[2::2]):
        if ch != "-":
            phrase = d[idx] + ch
            d_app(phrase)
            o_app(phrase)
        else:
            o_app(d[idx])

    sys.stdout.write("".join(out) + "\n")

if __name__ == "__main__":
    solve()
