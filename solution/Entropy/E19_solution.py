import sys


def main() -> None:
    data = sys.stdin.buffer.read().split()
    tot_orig = 0
    tot_comp = 0
    shrunk = 0
    for i in range(1, len(data), 2):
        o = int(data[i])
        c = int(data[i + 1])
        tot_orig += o
        tot_comp += c
        if c < o:
            shrunk += 1
    saved = tot_orig - tot_comp
    rate = (tot_comp * 10000) // tot_orig
    sys.stdout.write(f"{tot_orig} {tot_comp} {saved} {rate} {shrunk}\n")


if __name__ == "__main__":
    main()
