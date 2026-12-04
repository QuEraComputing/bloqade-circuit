import math

from bloqade import squin


@squin.kernel
def main():
    a, b = squin.qalloc(2)
    # entangle a and b, then measure a
    squin.h(a)
    squin.rz(math.pi / 4, a)
    squin.cx(a, b)
    m = squin.measure(a)
    # if: flip b back whenever a reads one
    if squin.is_one(m):
        squin.x(b)
    return squin.measure(b)
