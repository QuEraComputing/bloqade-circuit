import math

from bloqade import squin


@squin.kernel
def main():
    a, b = squin.qalloc(2)
    squin.h(a)
    squin.h(a)                 # cancels with the h above
    squin.h(b)
    squin.rz(math.pi / 4, b)
    squin.rz(math.pi / 2, b)   # merges with the rz above
    squin.t(a)
    squin.cx(a, b)
    squin.t(a)                 # folds with the first t across the cx
    return squin.measure(a), squin.measure(b)
