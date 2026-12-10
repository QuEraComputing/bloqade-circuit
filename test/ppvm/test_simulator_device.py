import math

import pytest
from kirin.dialects import ilist

from bloqade import squin
from bloqade.ppvm import GeneralizedTableauSimulator
from bloqade.decoders.dialects.annotate.types import MeasurementResultValue

ZERO = MeasurementResultValue.Zero
ONE = MeasurementResultValue.One
LOST = MeasurementResultValue.Lost


def _run_kernel(kernel, n_qubits: int, *, seed: int | None = None):
    options = {"min_abs_coeff": 1e-8}
    if seed is not None:
        options["seed"] = seed

    sim = GeneralizedTableauSimulator(n_qubits, options=options)
    return list(sim.task(kernel).run())


def test_basic_execution():
    @squin.kernel
    def main():
        q = squin.qalloc(85)

        squin.h(q[0])
        squin.t(q[0])

        for i in range(1, 85):
            squin.cx(q[0], q[i])

        squin.broadcast.t(q[1:5])

        m = squin.measure(q[80])

        if m == MeasurementResultValue.One:
            squin.x(q[81])

        return squin.broadcast.measure(q)

    # The CX chain entangles q[0..84]; measuring q[80] collapses every
    # qubit to the same value. The conditional `x(q[81])` then flips q[81]
    # to ZERO when q[80] is ONE, so q[81] is always ZERO and every other
    # qubit agrees with q[80].
    for seed in range(8):
        result = _run_kernel(main, 85, seed=seed)
        assert result[81] == ZERO
        bulk = [result[i] for i in range(85) if i != 81]
        assert all(m == bulk[0] for m in bulk)


def test_basis_state_gates_return_expected_measurements():
    @squin.kernel
    def main():
        q = squin.qalloc(6)

        squin.x(q[1])
        squin.y(q[2])

        squin.h(q[3])
        squin.z(q[3])
        squin.h(q[3])

        squin.rx(math.pi, q[4])
        squin.ry(math.pi, q[5])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 6) == [ZERO, ONE, ONE, ONE, ONE, ONE]


def test_measurement_predicates_distinguish_zero_one_and_loss():
    @squin.kernel
    def main():
        q = squin.qalloc(3)
        squin.x(q[1])
        squin.qubit_loss(1.0, q[2])
        m = squin.broadcast.measure(q)
        return (
            squin.broadcast.is_zero(m),
            squin.broadcast.is_one(m),
            squin.broadcast.is_lost(m),
        )

    is_zero, is_one, is_lost = GeneralizedTableauSimulator(3).task(main).run()
    assert list(is_zero) == [True, False, False]
    assert list(is_one) == [False, True, False]
    assert list(is_lost) == [False, False, True]


def test_bell_pair_measurements_are_correlated_after_collapse():
    @squin.kernel
    def main():
        q = squin.qalloc(4)

        squin.h(q[0])
        squin.cx(q[0], q[1])

        first = squin.measure(q[0])
        second = squin.measure(q[1])

        if squin.is_one(first):
            squin.x(q[2])

        if squin.is_one(second):
            squin.x(q[3])

        return squin.broadcast.measure(q)

    outcomes = {tuple(_run_kernel(main, 4, seed=seed)) for seed in range(16)}

    assert outcomes == {
        (ZERO, ZERO, ZERO, ZERO),
        (ONE, ONE, ONE, ONE),
    }


def test_reset_loss_and_deterministic_pauli_channels():
    @squin.kernel
    def main():
        q = squin.qalloc(5)

        squin.x(q[0])
        squin.reset(q[0])

        squin.x(q[1])
        measured_one = squin.measure(q[1])
        if measured_one == MeasurementResultValue.One:
            squin.reset(q[1])

        squin.qubit_loss(1.0, q[2])

        squin.bit_flip(1.0, q[3])

        squin.h(q[4])
        squin.single_qubit_pauli_channel(0.0, 0.0, 1.0, q[4])
        squin.h(q[4])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 5, seed=0) == [ZERO, ZERO, LOST, ONE, ONE]


def test_single_qubit_clifford_gates_with_adjoints():
    @squin.kernel
    def main():
        q = squin.qalloc(8)

        squin.s(q[0])

        squin.h(q[1])
        squin.s(q[1])
        squin.s(q[1])
        squin.h(q[1])

        squin.h(q[2])
        squin.s(q[2])
        squin.s_adj(q[2])
        squin.h(q[2])

        squin.sqrt_x(q[3])
        squin.sqrt_x(q[3])

        squin.sqrt_x(q[4])
        squin.sqrt_x_adj(q[4])

        squin.sqrt_y(q[5])
        squin.sqrt_y(q[5])

        squin.sqrt_y(q[6])
        squin.sqrt_y_adj(q[6])

        squin.h(q[7])
        squin.t(q[7])
        squin.t_adj(q[7])
        squin.h(q[7])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 8) == [ZERO, ONE, ZERO, ONE, ZERO, ONE, ZERO, ZERO]


def test_rz_leaves_z_eigenstates_unchanged():
    @squin.kernel
    def main():
        q = squin.qalloc(3)

        squin.rz(0.0, q[0])
        squin.rz(0.5, q[1])

        squin.x(q[2])
        squin.rz(math.pi, q[2])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 3) == [ZERO, ZERO, ONE]


def test_controlled_y_and_z_gates():
    @squin.kernel
    def main():
        q = squin.qalloc(6)

        squin.x(q[0])
        squin.cy(q[0], q[1])

        squin.x(q[2])
        squin.cz(q[2], q[3])

        squin.x(q[4])
        squin.x(q[5])
        squin.cz(q[4], q[5])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 6) == [ONE, ONE, ONE, ZERO, ONE, ONE]


def test_broadcast_ccz_as_toffoli():
    @squin.kernel
    def main():
        q = squin.qalloc(12)
        a = q[:4]
        b = q[4:8]
        target = q[8:12]

        # The four control pairs are 00, 01, 10, 11.
        squin.x(a[2])
        squin.x(a[3])
        squin.x(b[1])
        squin.x(b[3])
        squin.broadcast.h(target)
        squin.broadcast.ccz(a, b, target)
        squin.broadcast.h(target)
        return squin.broadcast.measure(q)

    result = _run_kernel(main, 12)
    assert result[:4] == [ZERO, ZERO, ONE, ONE]  # a
    assert result[4:8] == [ZERO, ONE, ZERO, ONE]  # b
    assert result[8:12] == [ZERO, ZERO, ZERO, ONE]  # a AND b


def test_ccz_changes_the_relative_phase_of_ghz():
    @squin.kernel
    def main():
        q = squin.qalloc(3)
        squin.h(q[0])
        squin.cx(q[0], q[1])
        squin.cx(q[0], q[2])
        squin.ccz(q[0], q[1], q[2])
        # Undo GHZ preparation: its minus sign becomes a deterministic one.
        squin.cx(q[0], q[2])
        squin.cx(q[0], q[1])
        squin.h(q[0])
        return squin.broadcast.measure(q)

    assert _run_kernel(main, 3) == [ONE, ZERO, ZERO]


@pytest.mark.parametrize("lost", range(3))
def test_ccz_with_a_lost_operand_preserves_the_other_qubits(lost):
    @squin.kernel
    def main():
        q = squin.qalloc(3)
        squin.broadcast.h(q)
        squin.qubit_loss(1.0, q[lost])
        squin.ccz(q[0], q[1], q[2])
        squin.broadcast.h(q)
        return squin.broadcast.measure(q)

    expected = [ZERO, ZERO, ZERO]
    expected[lost] = LOST
    assert _run_kernel(main, 3) == expected


def test_u3_and_phased_xz_gates():
    @squin.kernel
    def main():
        q = squin.qalloc(6)

        squin.u3(0.0, 0.0, 0.0, q[0])
        squin.u3(math.pi, 0.0, 0.0, q[1])
        squin.u3(0.0, math.pi, 0.0, q[2])

        squin.phased_xz(0.0, 0.0, 0.0, q[3])
        squin.phased_xz(math.pi, 0.0, 0.0, q[4])
        squin.phased_xz(0.0, math.pi, 0.0, q[5])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 6) == [ZERO, ONE, ZERO, ZERO, ONE, ZERO]


def test_depolarizing_channels_at_zero_probability_preserve_state():
    @squin.kernel
    def main():
        q = squin.qalloc(3)

        squin.depolarize(0.0, q[0])
        squin.depolarize2(0.0, q[1], q[2])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 3) == [ZERO, ZERO, ZERO]


def test_two_qubit_pauli_channel_applies_selected_pauli():
    @squin.kernel
    def main():
        q = squin.qalloc(4)

        zero_probs = ilist.IList(
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        )
        squin.two_qubit_pauli_channel(zero_probs, q[0], q[1])

        # Index 3 corresponds to the XI Pauli product in the order
        # {IX, IY, IZ, XI, XX, XY, XZ, YI, YX, YY, YZ, ZI, ZX, ZY, ZZ}, so the
        # control qubit gets flipped while the target qubit is untouched.
        xi_probs = ilist.IList(
            [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        )
        squin.two_qubit_pauli_channel(xi_probs, q[2], q[3])

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 4) == [ZERO, ZERO, ONE, ZERO]


def test_correlated_qubit_loss_loses_both_qubits_in_pair():
    @squin.kernel
    def main():
        q = squin.qalloc(4)

        squin.correlated_qubit_loss(1.0, ilist.IList([q[0], q[1]]))
        squin.correlated_qubit_loss(0.0, ilist.IList([q[2], q[3]]))

        return squin.broadcast.measure(q)

    assert _run_kernel(main, 4) == [LOST, LOST, ZERO, ZERO]


def test_correlated_qubit_loss_loses_the_partner_of_a_lost_qubit():
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.qubit_loss(1.0, q[0])
        squin.correlated_qubit_loss(1.0, ilist.IList([q[0], q[1]]))
        return squin.broadcast.measure(q)

    assert _run_kernel(main, 2) == [LOST, LOST]


def test_correlated_qubit_loss_rejects_groups_that_are_not_pairs():
    @squin.kernel
    def main():
        q = squin.qalloc(5)
        squin.broadcast.correlated_qubit_loss(1.0, ilist.IList([q[0:2], q[2:5]]))
        return squin.broadcast.measure(q)

    task = GeneralizedTableauSimulator(5).task(main)
    with pytest.raises(ValueError, match="pairs"):
        task.run()
    # The valid first pair isn't lost either: groups are checked first.
    assert task.state.loss_values() == [False] * 5


@squin.kernel
def bell_pair():
    q = squin.qalloc(2)
    squin.h(q[0])
    squin.cx(q[0], q[1])
    return squin.broadcast.measure(q)


def test_seeded_task_samples_new_outcomes_on_each_run():
    task = GeneralizedTableauSimulator(2, options={"seed": 1}).task(bell_pair)
    outcomes = {tuple(task.run()) for _ in range(50)}
    assert outcomes == {(ZERO, ZERO), (ONE, ONE)}


def test_tasks_with_the_same_seed_repeat_the_same_runs():
    def runs():
        task = GeneralizedTableauSimulator(2, options={"seed": 1}).task(bell_pair)
        return [tuple(task.run()) for _ in range(20)]

    assert runs() == runs()


def test_swap_exchanges_qubit_states():
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.x(q[0])
        squin.swap(q[0], q[1])
        return squin.broadcast.measure(q)

    assert _run_kernel(main, 2) == [ZERO, ONE]


def test_qubit_leakage_pins_the_measured_bit():
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.qubit_leakage(0.0, 1.0, q[0])
        squin.x(q[1])
        squin.qubit_leakage(1.0, 0.0, q[1])
        # Gates skip leaked qubits.
        squin.broadcast.x(q)
        return squin.broadcast.measure(q)

    assert _run_kernel(main, 2) == [ONE, ZERO]


def test_detector_and_observable_annotations_are_ignored():
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.x(q[0])
        ms = squin.broadcast.measure(q)
        squin.set_detector([ms[0]], coordinates=(0,))
        squin.set_observable([ms[1]])
        return ms

    assert _run_kernel(main, 2) == [ONE, ZERO]


@squin.kernel
def mismatched_cx():
    q = squin.qalloc(5)
    squin.broadcast.cx(q[0:3], q[3:5])


@squin.kernel
def mismatched_ccz():
    q = squin.qalloc(5)
    squin.broadcast.ccz(q[0:2], q[2:4], q[4:5])


@squin.kernel
def mismatched_depolarize2():
    q = squin.qalloc(5)
    squin.broadcast.depolarize2(0.0, q[0:3], q[3:5])


@squin.kernel
def mismatched_two_qubit_pauli_channel():
    q = squin.qalloc(5)
    probs = ilist.IList(
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
    )
    squin.broadcast.two_qubit_pauli_channel(probs, q[0:3], q[3:5])


@pytest.mark.parametrize(
    "kernel",
    [
        mismatched_cx,
        mismatched_ccz,
        mismatched_depolarize2,
        mismatched_two_qubit_pauli_channel,
    ],
)
def test_broadcast_rejects_mismatched_lengths(kernel):
    with pytest.raises(RuntimeError, match="Found"):
        GeneralizedTableauSimulator(5).task(kernel).run()


@squin.kernel
def allocate(n: int):
    q = squin.qalloc(n)
    return squin.broadcast.measure(q)


def test_simulator_sizes_the_tableau_from_address_analysis():
    @squin.kernel
    def main():
        q = squin.qalloc(3)
        squin.x(q[2])
        return squin.broadcast.measure(q)

    task = GeneralizedTableauSimulator().task(main)
    assert list(task.run()) == [ZERO, ZERO, ONE]
    assert task.state.n_qubits == 3


def test_simulator_needs_n_qubits_when_addresses_are_unresolved():
    with pytest.raises(ValueError, match="addresses must be resolved"):
        GeneralizedTableauSimulator().task(allocate, args=(2,))


@pytest.mark.parametrize("n_qubits", [0, -1])
def test_simulator_rejects_non_positive_n_qubits(n_qubits):
    with pytest.raises(ValueError, match="positive integer"):
        GeneralizedTableauSimulator(n_qubits).task(allocate, args=(2,))


def test_allocating_past_the_tableau_raises():
    task = GeneralizedTableauSimulator(1).task(allocate, args=(2,))
    with pytest.raises(ValueError, match="exceeds tableau size"):
        task.run()


def test_a_task_can_run_more_than_once():
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.x(q[1])
        return squin.broadcast.measure(q)

    task = GeneralizedTableauSimulator(2).task(main)
    assert list(task.run()) == [ZERO, ONE]
    assert list(task.run()) == [ZERO, ONE]


def test_reset_returns_lost_and_leaked_qubits_to_zero():
    # ppvm's convention. PyQrack leaves lost qubits lost (bloqade-circuit#938).
    @squin.kernel
    def main():
        q = squin.qalloc(2)
        squin.qubit_loss(1.0, q[0])
        squin.qubit_leakage(0.0, 1.0, q[1])
        squin.broadcast.reset(q)
        return squin.broadcast.measure(q)

    assert _run_kernel(main, 2) == [ZERO, ZERO]
