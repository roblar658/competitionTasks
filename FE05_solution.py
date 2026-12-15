import sys

def solve():
    data = sys.stdin.read().split()
    if not data:
        return

    f_s = int(data[0])
    q = int(data[1])

    ans = []
    for i in range(2, 2 + q):
        f = int(data[i])
        r = f % f_s
        ans.append(str(min(r, f_s - r)))

    print(" ".join(ans))

if __name__ == "__main__":
    solve()
