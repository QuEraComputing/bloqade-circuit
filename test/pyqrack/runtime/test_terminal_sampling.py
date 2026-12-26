from unittest.mock import patch

import numpy as np
import pytest

from bloqade import squin
from pyqrack import QrackSimulator
from bloqade.pyqrack import (
    StackMemorySimulator,
    DynamicMemorySimulator,
    MeasurementResultValue,
)


@squin.kernel
def chain(steps: int):
    q = squin.qalloc(4)
    for _ in range(steps):
        for i in range(3):
            squin.cx(q[i], q[i + 1])
            squin.rz(0.2, q[i + 1])
            squin.cx(q[i], q[i + 1])
        squin.broadcast.rx(0.1, q)
    return squin.broadcast.measure(q)


def test_loop_samples_once_and_collapses_last_shot():
    task = StackMemorySimulator(min_qubits=4).task(chain, args=(3,))
    task.run()
    with (
        patch.object(task.state, "reset", wraps=task.state.reset) as reset,
        patch.object(QrackSimulator, "out_ket", side_effect=AssertionError),
    ):
        outcomes = task.sample_terminal(24)
    assert reset.call_count == 1
    assert task.pyqrack_interp.global_measurement_id == 25 * 4
    assert sum(outcomes.values()) == pytest.approx(1)
    assert all(p * 24 == pytest.approx(round(p * 24)) for p in outcomes.values())
    assert all(type(bit) is MeasurementResultValue for key in outcomes for bit in key)
    register = task.state.sim_reg
    final = tuple(register.m(i) for i in range(4))
    assert final in outcomes
    assert tuple(register.m(i) for i in range(4)) == final


def test_asymmetric_joint_distribution_and_generator_state():
    @squin.kernel
    def correlated():
        q = squin.qalloc(4)
        squin.h(q[0])
        squin.cx(q[0], q[2])
        squin.ry(1.0471975511965976, q[1])
        squin.x(q[3])
        return squin.broadcast.measure(q)

    rng = np.random.default_rng(123)
    before = rng.bit_generator.state
    task = StackMemorySimulator(rng_state=rng).task(correlated)
    assert task.sample_terminal(10000) == pytest.approx(
        {
            (0, 0, 0, 1): 0.375,
            (1, 0, 1, 1): 0.375,
            (0, 1, 0, 1): 0.125,
            (1, 1, 1, 1): 0.125,
        },
        abs=0.04,
    )
    assert rng.bit_generator.state == before


@squin.kernel
def ordered():
    q = squin.qalloc(3)
    squin.x(q[0])
    return squin.broadcast.measure(q)


@pytest.mark.parametrize("shots", [0, 1, 2, 24, 1000, 10000])
def test_shots_and_order(shots):
    task = StackMemorySimulator().task(ordered)
    with patch.object(task.state, "reset", wraps=task.state.reset) as reset:
        assert task.sample_terminal(shots) == ({(1, 0, 0): 1.0} if shots else {})
    assert reset.call_count == min(shots, 1)
    assert task.pyqrack_interp.global_measurement_id == shots * 3


def assert_replayed(task, shots=7):
    with (
        patch.object(task.state, "reset", wraps=task.state.reset) as reset,
        patch.object(QrackSimulator, "measure_shots", side_effect=AssertionError),
    ):
        result = task.sample_terminal(shots)
    assert reset.call_count == shots
    return result


def test_mid_circuit_and_reset():
    @squin.kernel
    def mid():
        q = squin.qalloc(2)
        squin.h(q[0])
        squin.measure(q[0])
        squin.cx(q[0], q[1])
        squin.x(q[0])
        return squin.broadcast.measure(q)

    @squin.kernel
    def reset():
        q = squin.qalloc(1)
        squin.h(q[0])
        squin.reset(q[0])
        return squin.broadcast.measure(q)

    assert set(assert_replayed(StackMemorySimulator().task(mid), 64)) == {
        (0, 1),
        (1, 0),
    }
    assert assert_replayed(StackMemorySimulator().task(reset)) == {(0,): 1.0}


def test_seeded_noise_and_loss():
    @squin.kernel
    def noisy():
        q = squin.qalloc(1)
        squin.bit_flip(0.37, q[0])
        return squin.broadcast.measure(q)

    @squin.kernel
    def lossy():
        q = squin.qalloc(1)
        squin.qubit_loss(0.5, q[0])
        return squin.broadcast.measure(q)

    for kernel in (noisy, lossy):
        a, b = (np.random.default_rng(123) for _ in range(2))
        reference = StackMemorySimulator(rng_state=a).task(kernel).batch_run(64)
        assert (
            assert_replayed(StackMemorySimulator(rng_state=b).task(kernel), 64)
            == reference
        )
        assert a.bit_generator.state == b.bit_generator.state


def test_unsupported_registers_and_returns():
    @squin.kernel
    def partial():
        q = squin.qalloc(3)
        return squin.broadcast.measure(q[:2])

    @squin.kernel
    def reverse():
        q = squin.qalloc(2)
        squin.x(q[0])
        return squin.broadcast.measure([q[1], q[0]])

    @squin.kernel
    def processed():
        q = squin.qalloc(1)
        return squin.broadcast.measure(q)[0]

    assert assert_replayed(StackMemorySimulator().task(partial)) == {(0, 0): 1.0}
    assert assert_replayed(StackMemorySimulator().task(reverse)) == {(0, 1): 1.0}
    assert assert_replayed(StackMemorySimulator().task(processed)) == {0: 1.0}
    for device in (
        StackMemorySimulator(min_qubits=4),
        DynamicMemorySimulator(),
        StackMemorySimulator(options={"noise": 0}),
    ):
        assert assert_replayed(device.task(ordered)) == {(1, 0, 0): 1.0}


def test_helper_and_side_effects(capsys):
    from kirin.dialects import debug

    @squin.kernel
    def helper():
        q = squin.qalloc(1)
        debug.info("per shot")
        return q

    @squin.kernel
    def with_helper():
        q = helper()
        return squin.broadcast.measure(q)

    assert assert_replayed(StackMemorySimulator().task(with_helper)) == {(0,): 1.0}
    assert capsys.readouterr().out.count("per shot") == 7


def test_chunk_sizes_and_last_shot():
    task = StackMemorySimulator().task(ordered)
    with patch.object(
        QrackSimulator, "measure_shots", side_effect=lambda q, n: [4] * n
    ) as sample:
        assert task.sample_terminal(4100) == {
            (0, 0, 1): 4099 / 4100,
            (1, 0, 0): 1 / 4100,
        }
        assert [call.args for call in sample.call_args_list] == [
            ([0, 1, 2], 4096),
            ([0, 1, 2], 3),
        ]
    assert tuple(task.state.sim_reg.m(i) for i in range(3)) == (1, 0, 0)


def test_invalid_native_shot_count():
    with patch.object(QrackSimulator, "measure_shots", return_value=[]):
        with pytest.raises(RuntimeError, match="number of samples"):
            StackMemorySimulator().task(ordered).sample_terminal(24)
