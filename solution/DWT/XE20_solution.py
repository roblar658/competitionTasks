import sys


def solve() -> None:
    nums = list(map(int, sys.stdin.buffer.read().split()))
    if not nums:
        return
    out = [
        f"{(rl := ((r - 1) >> l) + 1)} {(cl := ((c - 1) >> l) + 1)} {r * c - rl * cl}"
        for r, c, l in zip(nums[1::3], nums[2::3], nums[3::3])
    ]
    sys.stdout.write("\n".join(out) + "\n")


if __name__ == "__main__":
    solve()
