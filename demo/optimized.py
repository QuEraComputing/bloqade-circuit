import math

from bloqade import squin


@squin.kernel
def main():
    a, b = squin.qalloc(2)
    squin.h(b)
    squin.rz(3 * math.pi / 4, b)   # one rz with the summed angle
    squin.cx(a, b)
    squin.s(a)                     # t and t on the same parity give s
    return squin.measure(a), squin.measure(b)
