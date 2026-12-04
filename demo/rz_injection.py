import math

from bloqade import squin


@squin.kernel
def main():
    data = squin.qalloc(1)[0]
    squin.h(data)

    def attempt(data, theta):
        anc = squin.qalloc(1)[0]
        squin.h(anc)
        squin.rz(theta, anc)               # the resource state rz(theta)|+>
        squin.cx(data, anc)
        done = squin.is_zero(squin.measure(anc))
        return done, 2 * theta             # a 1 applied rz(-theta), so try 2 theta

    squin.repeat_until_success(attempt, data, math.pi / 2)
    squin.s_adj(data)                      # map |+i> to |0>
    squin.h(data)
    return squin.measure(data)
