import sys


def solve():
    data = sys.stdin.read().split()
    if not data:
        return

    n = int(data[0])
    numbers = map(int, data[1 : n + 1])

    result = "".join("1" * x + "0" for x in numbers)
    print(result)


if __name__ == "__main__":
    solve()
