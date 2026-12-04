from typing import Any

import pytest
from kirin import ir
from kirin.dialects import ilist
from kirin.validation import ValidationSuite
from kirin.ir.exception import ValidationErrorGroup

from bloqade import squin, native
from bloqade.types import Qubit
from bloqade.rewrite.passes import AggressiveUnroll
from bloqade.native.dialects import gate as native_gate
from bloqade.native.upstream import SquinToNative
from bloqade.analysis.validation.simple_nocloning import FlatKernelNoCloningValidation


def _to_flat_native(kernel: ir.Method) -> ir.Method:
    native_kernel = SquinToNative().emit(kernel, no_raise=False)
    AggressiveUnroll(native_kernel.dialects, no_raise=False).fixpoint(native_kernel)
    return native_kernel


def _messages(kernel: ir.Method) -> list[str]:
    _, errors = FlatKernelNoCloningValidation().run(kernel)
    # Every violation must come from a native gate: after `SquinToNative` no
    # squin gate is left for the squin impls to flag instead.
    assert all(
        isinstance(error.node, ir.Statement)
        and error.node.dialect is native_gate.dialect
        for error in errors
    )
    return sorted(str(error.args[0]) for error in errors)


def test_r_with_a_repeated_qubit():
    @squin.kernel
    def kernel():
        q = squin.qalloc(2)
        squin.broadcast.x(ilist.IList([q[0], q[0]]))

    assert _messages(_to_flat_native(kernel)) == [
        "Gate R applies to the qubits {0} more than once."
    ]


def test_rz_with_a_repeated_qubit():
    @squin.kernel
    def kernel():
        q = squin.qalloc(2)
        squin.broadcast.rz(0.25, ilist.IList([q[1], q[1]]))

    assert _messages(_to_flat_native(kernel)) == [
        "Gate RZ applies to the qubits {1} more than once."
    ]


def test_cz_sharing_a_qubit_between_control_and_target():
    @squin.kernel
    def kernel():
        q = squin.qalloc(2)
        squin.broadcast.cz(ilist.IList([q[0]]), ilist.IList([q[0]]))

    assert _messages(_to_flat_native(kernel)) == [
        "Gate C_Z applies to the qubits {0} more than once."
    ]


def test_cz_repeating_a_control():
    @squin.kernel
    def kernel():
        q = squin.qalloc(3)
        squin.broadcast.cz(ilist.IList([q[0], q[0]]), ilist.IList([q[1], q[2]]))

    assert _messages(_to_flat_native(kernel)) == [
        "Gate C_Z applies to the qubits {0} more than once."
    ]


def test_every_violation_is_reported():
    @squin.kernel
    def kernel():
        q = squin.qalloc(3)
        squin.broadcast.x(ilist.IList([q[0], q[0]]))
        squin.broadcast.cz(ilist.IList([q[1]]), ilist.IList([q[1]]))
        squin.broadcast.rz(0.25, ilist.IList([q[2], q[2]]))

    native_kernel = _to_flat_native(kernel)
    assert _messages(native_kernel) == [
        "Gate C_Z applies to the qubits {1} more than once.",
        "Gate R applies to the qubits {0} more than once.",
        "Gate RZ applies to the qubits {2} more than once.",
    ]

    result = ValidationSuite([FlatKernelNoCloningValidation]).validate(native_kernel)
    assert result.error_count() == 3
    with pytest.raises(ValidationErrorGroup):
        result.raise_if_invalid()


def test_unresolved_registers_are_skipped():
    """A register that `AddressAnalysis` cannot resolve is not judged.

    Both CZ operands are the same argument, so this is a real violation, but one
    the analysis cannot see without knowing which qubits `qs` holds.
    """

    @squin.kernel
    def kernel(qs: ilist.IList[Qubit, Any]):
        squin.broadcast.x(qs)
        squin.broadcast.cz(qs, qs)

    assert _messages(_to_flat_native(kernel)) == []


def test_distinct_qubits_are_valid():
    @squin.kernel
    def kernel():
        q = squin.qalloc(3)
        squin.broadcast.x(ilist.IList([q[0], q[1]]))
        squin.broadcast.rz(0.25, ilist.IList([q[1], q[2]]))
        squin.broadcast.cz(ilist.IList([q[0]]), ilist.IList([q[1]]))
        # The same qubit in two separate gates is fine.
        squin.cx(q[0], q[2])

    assert _messages(_to_flat_native(kernel)) == []


def test_native_kernel():
    """A kernel written in the native dialect needs no `SquinToNative`."""

    @native.kernel
    def kernel():
        q = squin.qalloc(2)
        native.broadcast.cz(ilist.IList([q[0]]), ilist.IList([q[0]]))

    AggressiveUnroll(kernel.dialects, no_raise=False).fixpoint(kernel)

    assert _messages(kernel) == ["Gate C_Z applies to the qubits {0} more than once."]
