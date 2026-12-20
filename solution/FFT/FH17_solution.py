from decimal import Decimal, MAX_EMAX, MIN_EMIN, localcontext
import sys


def main() -> None:
    data = sys.stdin.read().split()
    if not data:
        return
    a_str, b_str = data[0], data[1]
    if a_str == "0" or b_str == "0":
        sys.stdout.write("0\n")
        return
    with localcontext() as ctx:
        ctx.prec = len(a_str) + len(b_str) + 8
        ctx.Emax = MAX_EMAX
        ctx.Emin = MIN_EMIN
        res = Decimal(a_str) * Decimal(b_str)
    sys.stdout.write(f"{res}\n")


if __name__ == "__main__":
    main()
