import math

import cirq
import numpy as np
import pytest
from kirin import types
from kirin.passes import inline
from kirin.dialects import ilist

from bloqade import squin
from bloqade.pyqrack import DynamicMemorySimulator
from bloqade.cirq_utils import emit_circuit, load_circuit


def basic_circuit():
    qubit = cirq.GridQubit(0, 0)
    qubit2 = cirq.GridQubit(1, 0)

    # Create a circuit.
    return cirq.Circuit(
        cirq.X(qubit),
        cirq.Y(qubit2),
        cirq.Z(qubit),
        cirq.H(qubit),
        cirq.S(qubit),
        cirq.T(qubit2),
        cirq.Rx(rads=math.pi / 4).on(qubit),
        cirq.Ry(rads=math.pi / 3).on(qubit2),
        cirq.Rz(rads=math.pi / 10).on(qubit),
        cirq.CX(qubit2, qubit),
        cirq.CZ(qubit, qubit2),
        cirq.measure(qubit, key="m"),  # Measurement.
    )


def tagged_circuit():
    q = cirq.LineQubit.range(2)
    return cirq.Circuit(cirq.H(q[0]).with_tags("FOO"), cirq.CX(*q).with_tags("BAR"))


def controlled_gates():
    q0 = cirq.NamedQubit("q0")
    q1 = cirq.NamedQubit("q1")

    return cirq.Circuit(
        cirq.H(q1),
        cirq.X(q0).controlled_by(q1),
        cirq.Y.on(q0).controlled_by(q1),
        cirq.measure(q0, q1),
    )


def phased_gates():
    q0 = cirq.LineQubit(0)

    return cirq.Circuit(
        cirq.PhasedXPowGate(phase_exponent=0.1 * math.pi).on(q0),
        cirq.PhasedXZGate(
            x_exponent=0.1 * math.pi,
            z_exponent=0.2 * math.pi,
            axis_phase_exponent=0.3 * math.pi,
        ).on(q0),
        cirq.measure(q0),
    )


def reset_circuit():
    q = cirq.LineQubit.range(2)
    return cirq.Circuit(
        cirq.reset(q[0]), cirq.ResetChannel().on_each(*q), cirq.measure(*q)
    )


def pow_gate_circuit():
    q0 = cirq.LineQubit(0)
    q1 = cirq.LineQubit(1)

    return cirq.Circuit(
        cirq.X(q0) ** 0.5,
        cirq.X(q0) ** 0.123,
        cirq.X(q1) ** -1,
        cirq.Y(q1) ** 0.3,
        cirq.Y(q0) ** 0.123,
        cirq.Y(q1) ** -1,
        cirq.Z(q0) ** 0.25,
        cirq.Z(q1) ** 0.5,
        cirq.Z(q0) ** -1,
        cirq.Z(q1) ** 0.123,
        cirq.H(q1) ** -1,
        cirq.H(q0) ** 0.3,
        cirq.H(q0) ** 0.5,
        cirq.measure(q0, q1),
    )


def two_qubit_pow_gates():
    q0 = cirq.LineQubit(0)
    q1 = cirq.LineQubit(1)

    return cirq.Circuit(
        cirq.CX(q0, q1) ** 2, cirq.CZ(q0, q1) ** -1, cirq.measure(q0, q1)
    )


def swap_circuit():
    q0 = cirq.LineQubit(0)
    q1 = cirq.LineQubit(1)

    print(cirq.decompose_once(cirq.SWAP(q0, q1)))

    return cirq.Circuit(
        cirq.X(q0),
        cirq.SWAP(q0, q1),
        cirq.ISWAP(q0, q1),
        cirq.measure(q0),  # should always be 1
    )


def parity_gate_circuit():
    q0 = cirq.LineQubit(0)
    q1 = cirq.LineQubit(1)

    return cirq.Circuit(
        cirq.XX(q0, q1), cirq.YY(q0, q1), cirq.ZZ(q0, q1), cirq.measure(q0, q1)
    )


def three_qubit_gates():
    q = [cirq.LineQubit(i) for i in range(3)]

    print(cirq.decompose_once(cirq.CSWAP(*q)))

    return cirq.Circuit(
        cirq.CCX(*q),
        cirq.CCZ(*q),
        cirq.CSWAP(*q),
    )


def bit_flip():
    q = cirq.LineQubit(0)

    return cirq.Circuit(
        cirq.X(q),
        cirq.bit_flip(0.1).on(q),
    )


def amplitude_damping():
    q = cirq.LineQubit(0)

    # NOTE: currently not supported -- marked as xfail below
    return cirq.Circuit(
        cirq.amplitude_damp(0.1).on(q),
        cirq.generalized_amplitude_damp(p=0.1, gamma=0.05).on(q),
    )


def depolarizing_channels():
    q = cirq.LineQubit.range(2)

    return cirq.Circuit(
        cirq.depolarize(0.1)(q[0]),
        cirq.asymmetric_depolarize(p_x=0.1)(q[0]),
        cirq.asymmetric_depolarize(error_probabilities={"XY": 0.1})(*q),
        cirq.measure(q),
    )


def nested_circuit():
    q = cirq.LineQubit.range(3)

    return cirq.Circuit(
        cirq.H(q[0]),
        cirq.CircuitOperation(
            cirq.Circuit(cirq.H(q[1]), cirq.CX(q[1], q[2])).freeze(),
            use_repetition_ids=False,
        ),
        cirq.measure(*q),
    )


@pytest.mark.parametrize(
    "circuit_f",
    [
        basic_circuit,
        tagged_circuit,
        controlled_gates,
        parity_gate_circuit,
        phased_gates,
        pow_gate_circuit,
        two_qubit_pow_gates,
        swap_circuit,
        three_qubit_gates,
        nested_circuit,
        bit_flip,
        depolarizing_channels,
        reset_circuit,
    ],
)
def test_circuit(circuit_f, run_sim: bool = False):
    circuit = circuit_f()

    print("Circuit:")
    print(circuit)

    if run_sim:
        # NOTE: to make sure the circuit is actually valid in cirq
        simulator = cirq.Simulator()
        simulator.run(circuit, repetitions=1)

    kernel = load_circuit(circuit)

    kernel.print()

    # make sure we produce a valid kernel by running it
    sim = DynamicMemorySimulator()
    ket = sim.state_vector(kernel=kernel)
    print(ket)


def test_return_register():
    circuit = basic_circuit()
    kernel = load_circuit(circuit, return_register=True)
    kernel.print()

    assert isinstance(kernel.return_type, types.Generic)
    assert kernel.return_type.body.is_subseteq(ilist.IListType)


def test_passing_in_register():
    circuit = pow_gate_circuit()
    print(circuit)
    kernel = load_circuit(circuit, register_as_argument=True)
    kernel.print()


def test_passing_and_returning_register():
    circuit = pow_gate_circuit()
    print(circuit)
    kernel = load_circuit(circuit, register_as_argument=True, return_register=True)
    kernel.print()


def test_nesting_lowered_circuit():
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(cirq.H(q[0]), cirq.CX(*q))

    get_entangled_qubits = load_circuit(
        circuit, return_register=True, kernel_name="get_entangled_qubits"
    )
    get_entangled_qubits.print()

    entangle_qubits = load_circuit(
        circuit, register_as_argument=True, kernel_name="entangle_qubits"
    )

    @squin.kernel
    def main():
        qreg = get_entangled_qubits()
        qreg2 = squin.qalloc(1)
        entangle_qubits([qreg[1], qreg2[0]])
        return squin.broadcast.measure(qreg2)

    # if you get up to here, the validation works
    main.print()

    # inline to see if the IR is correct
    inline.InlinePass(main.dialects)(main)

    main.print()


def test_classical_control(run_sim: bool = False):
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(
        cirq.H(q[0]),
        cirq.measure(q[0]),
        cirq.X(q[1]).with_classical_controls("q(0)"),
        cirq.measure(q[1]),
    )

    print(circuit)

    if run_sim:
        simulator = cirq.Simulator()
        simulator.run(circuit, repetitions=1)

    kernel = load_circuit(circuit)
    kernel.print()


def test_classical_control_register():
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(
        cirq.H(q[0]),
        cirq.measure(q, key="test"),
        cirq.X(q[1]).with_classical_controls("test"),
        cirq.measure(q[1]),
    )

    print(circuit)

    kernel = load_circuit(circuit)
    kernel.print()


def test_multiple_classical_controls(run_sim: bool = False):
    q = cirq.LineQubit.range(2)
    q2 = cirq.GridQubit(0, 1)
    circuit = cirq.Circuit(
        cirq.H(q[0]),
        cirq.H(q2),
        cirq.measure(q, key="test"),
        cirq.measure(q2),
        cirq.X(q[1]).with_classical_controls("test", "q(0, 1)"),
        cirq.measure(q[1]),
    )

    print(circuit)

    if run_sim:
        sim = cirq.Simulator()
        sim.run(circuit)

    kernel = load_circuit(circuit)
    kernel.print()


def test_ghz_simulation():
    q = cirq.LineQubit.range(2)

    # NOTE: uses native gateset
    circuit = cirq.Circuit(
        cirq.PhasedXZGate(x_exponent=0.5, z_exponent=0.0, axis_phase_exponent=0.5).on(
            q[0]
        ),
        cirq.PhasedXZGate(x_exponent=0.5, z_exponent=0.0, axis_phase_exponent=0.5).on(
            q[1]
        ),
        cirq.CZ(*q),
        cirq.PhasedXZGate(x_exponent=1.0, z_exponent=0.0, axis_phase_exponent=0.5).on(
            q[0]
        ),
        cirq.PhasedXZGate(x_exponent=0.5, z_exponent=1.0, axis_phase_exponent=0.5).on(
            q[1]
        ),
    )

    print(circuit)

    # manually written kernel
    @squin.kernel
    def manual():
        q = squin.qalloc(2)
        squin.broadcast.s_adj(q)
        squin.broadcast.rx(math.pi / 2, q)
        squin.broadcast.s(q)
        squin.cz(q[0], q[1])
        squin.broadcast.s_adj(q)
        squin.x(q[0])
        squin.rx(math.pi / 2, q[1])
        squin.broadcast.s(q)
        squin.z(q[1])

    # lower from circuit
    kernel = load_circuit(circuit)
    cirq_sim = cirq.Simulator().simulate(circuit)

    sim = DynamicMemorySimulator()
    ket_manual = sim.state_vector(manual)

    ket_kernel = sim.state_vector(kernel)

    for ket in (ket_manual, ket_kernel, cirq_sim.final_state_vector):
        assert np.allclose(ket[1:3], 0, atol=1e-6)
        assert math.isclose(abs(ket[0]) ** 2, 0.5, abs_tol=1e-5)
        assert math.isclose(abs(ket[3]) ** 2, 0.5, abs_tol=1e-5)


def test_kernel_with_args():

    @squin.kernel
    def main(n: int):
        q = squin.qalloc(n)
        for i in range(n):
            squin.x(q[i])

    n_arg = 3
    circuit = emit_circuit(main, args=(n_arg,))
    print(circuit)

    q = cirq.LineQubit.range(n_arg)
    expected_circuit = cirq.Circuit()
    for i in range(n_arg):
        expected_circuit.append(cirq.X(q[i]))

    assert circuit == expected_circuit

    @squin.kernel
    def multi_arg(n: int, p: float):
        q = squin.qalloc(n)
        squin.h(q[0])

        if p > 0:
            squin.h(q[1])

    circuit = emit_circuit(multi_arg, args=(3, 0.1))

    print(circuit)


def test_trotter():

    # NOTE: stolen from jonathan's tutorial
    def trotter_layer(
        qubits, dt: float = 0.01, J: float = 1, h: float = 1
    ) -> cirq.Circuit:
        """
        Cirq builder function that returns a circuit of
        a Trotter step of the 1D transverse Ising model
        """
        op_zz = cirq.ZZ ** (dt * J / math.pi)
        op_x = cirq.X ** (dt * h / math.pi)
        circuit = cirq.Circuit()
        for i in range(0, len(qubits) - 1, 2):
            circuit.append(op_zz.on(qubits[i], qubits[i + 1]))
        for i in range(1, len(qubits) - 1, 2):
            circuit.append(op_zz.on(qubits[i], qubits[i + 1]))
        for i in range(len(qubits)):
            circuit.append(op_x.on(qubits[i]))
        return circuit

    N = 4
    steps = 10
    dt = 0.01
    J = 1
    h = 1

    qubits = cirq.LineQubit.range(N)
    circuit = cirq.Circuit()
    for _ in range(steps):
        circuit += trotter_layer(qubits, dt, J, h)

    main = load_circuit(circuit)

    # actually run
    cirq_statevector = cirq.Simulator().simulate(circuit).state_vector()
    sim = DynamicMemorySimulator()
    ket = sim.state_vector(main)

    assert math.isclose(
        np.abs(np.dot(np.conj(ket), cirq_statevector)) ** 2, 1.0, abs_tol=1e-3
    )


def test_cirq_roundtrip_state_vector():
    """Integration test: Cirq circuit -> load_circuit -> emit_circuit -> Cirq; compare final states."""
    q = cirq.LineQubit.range(3)
    circuit = cirq.Circuit(
        cirq.H(q[0]),
        cirq.CX(q[0], q[1]),
        cirq.PhasedXZGate(x_exponent=0.5, z_exponent=0.0, axis_phase_exponent=0.25).on(
            q[0]
        ),
        cirq.Rz(rads=math.pi / 4).on(q[1]),
        cirq.CZ(q[0], q[1]),
        cirq.X(q[2]),
    )
    kernel = load_circuit(circuit)
    round_trip = emit_circuit(kernel)
    orig_sim = cirq.Simulator().simulate(circuit)
    rt_sim = cirq.Simulator().simulate(round_trip)
    np.testing.assert_allclose(
        np.abs(np.dot(np.conj(orig_sim.final_state_vector), rt_sim.final_state_vector))
        ** 2,
        1.0,
        atol=1e-5,
        err_msg="Round-trip Cirq -> load -> emit -> Cirq should preserve the final state vector.",
    )


@pytest.mark.parametrize("exponent", [1, 3, -1])
def test_swap_odd_integer_exponent_lowering(exponent):
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(cirq.SWAP(*q) ** exponent)

    kernel = load_circuit(circuit)
    gates = [
        stmt
        for stmt in kernel.callable_region.walk()
        if isinstance(stmt, squin.gate.stmts.Gate)
    ]

    assert len(gates) == 1
    assert isinstance(gates[0], squin.gate.stmts.Swap)


def test_swap_roundtrip_state_vector():
    """Integration test: Cirq SWAP -> load_circuit -> emit_circuit -> Cirq; compare final states."""
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(cirq.X(q[0]), cirq.SWAP(q[0], q[1]))

    kernel = load_circuit(circuit)

    emitted = [
        stmt
        for stmt in kernel.callable_region.walk()
        if isinstance(stmt, squin.gate.stmts.Swap)
    ]
    assert len(emitted) == 1

    round_trip = emit_circuit(kernel)
    orig_sim = cirq.Simulator().simulate(circuit)
    rt_sim = cirq.Simulator().simulate(round_trip)
    np.testing.assert_allclose(
        np.abs(np.dot(np.conj(orig_sim.final_state_vector), rt_sim.final_state_vector))
        ** 2,
        1.0,
        atol=1e-5,
        err_msg="Round-trip Cirq -> load -> emit -> Cirq should preserve the SWAP final state vector.",
    )


@pytest.mark.parametrize("exponent", [1, 3, -1])
def test_ccz_odd_integer_exponent_lowering(exponent):
    q = cirq.LineQubit.range(3)
    circuit = cirq.Circuit(cirq.CCZ(*q) ** exponent)

    kernel = load_circuit(circuit)
    gates = [
        stmt
        for stmt in kernel.callable_region.walk()
        if isinstance(stmt, squin.gate.stmts.Gate)
    ]

    assert len(gates) == 1
    assert isinstance(gates[0], squin.gate.stmts.CCZ)


def test_ccz_roundtrip_state_vector():
    """Integration test: Cirq CCZ -> load_circuit -> emit_circuit -> Cirq; compare final states."""
    q = cirq.LineQubit.range(3)
    circuit = cirq.Circuit(
        cirq.X(q[0]), cirq.X(q[1]), cirq.H(q[2]), cirq.CCZ(*q), cirq.H(q[2])
    )

    kernel = load_circuit(circuit)

    emitted = [
        stmt
        for stmt in kernel.callable_region.walk()
        if isinstance(stmt, squin.gate.stmts.CCZ)
    ]
    assert len(emitted) == 1

    round_trip = emit_circuit(kernel)
    orig_sim = cirq.Simulator().simulate(circuit)
    rt_sim = cirq.Simulator().simulate(round_trip)
    np.testing.assert_allclose(
        np.abs(np.dot(np.conj(orig_sim.final_state_vector), rt_sim.final_state_vector))
        ** 2,
        1.0,
        atol=1e-5,
        err_msg="Round-trip Cirq -> load -> emit -> Cirq should preserve the CCZ final state vector.",
    )


@pytest.mark.parametrize("exponent", [1, 3, -1])
def test_zzpow_odd_integer_exponent_lowering(exponent):
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(cirq.ZZ(*q) ** exponent)

    kernel = load_circuit(circuit)
    gates = [
        stmt
        for stmt in kernel.callable_region.walk()
        if isinstance(stmt, squin.gate.stmts.Gate)
    ]

    assert all(isinstance(stmt, squin.gate.stmts.Z) for stmt in gates)
    assert sum(isinstance(stmt, squin.gate.stmts.Z) for stmt in gates) >= 2


def test_zzpow_odd_integer_exponent_unitary():
    q = cirq.LineQubit.range(2)
    circuit = cirq.Circuit(cirq.X(q[0]), cirq.ZZ(*q))

    kernel = load_circuit(circuit)
    ket = np.asarray(DynamicMemorySimulator().state_vector(kernel))

    populated = [i for i, a in enumerate(ket) if abs(a) > 1e-6]
    assert populated == [1]


def test_squin_annotations_are_ignored_when_emitting_cirq():
    @squin.kernel
    def annotated():
        q = squin.qalloc(2)
        squin.h(q[0])
        ms = squin.broadcast.measure(q)
        squin.set_detector([ms[0]], coordinates=(0,))
        squin.set_observable([ms[1]])

    circuit = emit_circuit(annotated)
    operations = list(circuit.all_operations())

    assert len(operations) == 2
    assert isinstance(operations[0].gate, cirq.HPowGate)
    assert isinstance(operations[1].gate, cirq.MeasurementGate)


def test_circuit_operation_qubit_map():
    # Regression for #873: the qubit_map of a CircuitOperation was ignored.
    q0, q1 = cirq.LineQubit.range(2)
    sub = cirq.CircuitOperation(cirq.FrozenCircuit(cirq.H(q0))).with_qubits(q1)
    circuit = cirq.Circuit(cirq.X(q0), sub)

    ops = list(emit_circuit(load_circuit(circuit)).all_operations())

    assert ops == [cirq.X(q0), cirq.H(q1)]


def test_nested_circuit_operation_qubit_map():
    q = cirq.LineQubit.range(3)
    inner = cirq.CircuitOperation(cirq.FrozenCircuit(cirq.CX(q[0], q[1])))
    outer = cirq.CircuitOperation(cirq.FrozenCircuit(cirq.H(q[0]), inner))
    circuit = cirq.Circuit(
        cirq.X(q[2]), outer.with_qubit_mapping({q[0]: q[1], q[1]: q[2]})
    )

    emitted = emit_circuit(load_circuit(circuit))

    # load_circuit relabels the qubits it sees (q1, q2 -> 0, 1), so compare unitaries.
    # Ignoring either qubit_map would put a gate on q0 and add a third qubit.
    assert len(emitted.all_qubits()) == 2
    assert cirq.allclose_up_to_global_phase(
        cirq.unitary(emitted), cirq.unitary(circuit)
    )


def test_circuit_operation_inverse():
    q = cirq.LineQubit(0)
    circuit = cirq.Circuit(
        cirq.CircuitOperation(cirq.FrozenCircuit(cirq.S(q), cirq.T(q)), repetitions=-1)
    )

    emitted = emit_circuit(load_circuit(circuit))

    assert cirq.allclose_up_to_global_phase(
        cirq.unitary(emitted),
        cirq.unitary(cirq.Circuit(cirq.T(q) ** -1, cirq.S(q) ** -1)),
    )


def test_circuit_operation_repetitions_not_supported():
    q = cirq.LineQubit(0)
    for reps in (2, -2):
        circuit = cirq.Circuit(
            cirq.CircuitOperation(cirq.FrozenCircuit(cirq.H(q)), repetitions=reps)
        )
        with pytest.raises(Exception):
            load_circuit(circuit)
