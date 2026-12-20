import sys

def main():
    data = sys.stdin.buffer.read().split()
    n = int(data[0])
    t = int(data[1])
    nt = -t
    if data[2] == b"HARD":
        out = [tok if ((v := int(tok)) >= t or v <= nt) else b"0" for tok in data[3:]]
        nz = n - out.count(b"0")
        sys.stdout.buffer.write(f"{nz}\n".encode() + b" ".join(out) + b"\n")
    else:
        out = [str(v - t) if (v := int(tok)) > t else (str(v + t) if v < nt else "0") for tok in data[3:]]
        nz = n - out.count("0")
        sys.stdout.write(f"{nz}\n" + " ".join(out) + "\n")

if __name__ == "__main__":
    main()
