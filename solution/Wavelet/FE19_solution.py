import sys

def main():
    it = map(int, sys.stdin.buffer.read().split())
    next(it)
    best_i = 0
    best_abs = -1
    best_d = 0
    for i, (a, b) in enumerate(zip(it, it)):
        d = a - b
        ad = -d if d < 0 else d
        if ad > best_abs:
            best_abs = ad
            best_d = d
            best_i = i
    sys.stdout.write(f"{best_i} {best_abs} {best_d}\n")

if __name__ == "__main__":
    main()
