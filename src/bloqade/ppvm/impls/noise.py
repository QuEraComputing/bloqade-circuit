# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

from typing import Any

from kirin import interp
from kirin.dialects import ilist

from bloqade.squin import noise

from ..qubit import GeneralizedTableauQubit
from .._interp import GeneralizedTableauInterpreter


@noise.dialect.register(key="generalized_tableau")
class NoiseMethods(interp.MethodTable):
    """Apply squin noise channels to the tableau."""

    @interp.impl(noise.stmts.Depolarize)
    def depolarize(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.Depolarize,
    ):
        """Apply single-qubit depolarizing noise to each qubit."""
        p = frame.get(stmt.p)
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        for qbit in qubits:
            interp_.backend.depolarize1(qbit.addr, p=p)

    @interp.impl(noise.stmts.Depolarize2)
    def depolarize2(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.Depolarize2,
    ):
        """Apply two-qubit depolarizing noise to each control and target pair."""
        p = frame.get(stmt.p)
        controls: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.controls)
        targets: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.targets)
        for control, target in zip(controls, targets):
            interp_.backend.depolarize2(control.addr, target.addr, p=p)

    @interp.impl(noise.stmts.SingleQubitPauliChannel)
    def single_qubit_pauli_channel(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.SingleQubitPauliChannel,
    ):
        """Apply X, Y and Z errors with probabilities `px`, `py` and `pz`."""
        px = frame.get(stmt.px)
        py = frame.get(stmt.py)
        pz = frame.get(stmt.pz)
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)

        ps = [px, py, pz]
        for qbit in qubits:
            interp_.backend.pauli_error(qbit.addr, p=ps)

    @interp.impl(noise.stmts.TwoQubitPauliChannel)
    def two_qubit_pauli_channel(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.TwoQubitPauliChannel,
    ):
        """Apply a two-qubit Pauli channel to each control and target pair."""
        ps = frame.get(stmt.probabilities)
        controls: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.controls)
        targets: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.targets)

        for control, target in zip(controls, targets):
            interp_.backend.two_qubit_pauli_error(control.addr, target.addr, p=ps)

    @interp.impl(noise.stmts.QubitLoss)
    def qubit_loss(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.QubitLoss,
    ):
        """Lose each qubit with probability `p`."""
        p = frame.get(stmt.p)
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        for qbit in qubits:
            interp_.backend.loss_channel(qbit.addr, p)

    @interp.impl(noise.stmts.CorrelatedQubitLoss)
    def correlated_qubit_loss(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: noise.stmts.CorrelatedQubitLoss,
    ):
        """Lose both qubits of each pair together with probability `p`.

        Raises:
            ValueError: If a group in `qubits` doesn't have exactly two qubits.
        """
        p = frame.get(stmt.p)
        ps = [p, 0, 0]
        qubits: list[list[GeneralizedTableauQubit]] = frame.get(stmt.qubits)
        for qubit_group in qubits:
            if len(qubit_group) != 2:
                raise ValueError("Correlated loss only supported for qubit pairs!")
            addr0, addr1 = [qbit.addr for qbit in qubit_group]
            interp_.backend.correlated_loss_channel(addr0, addr1, ps)
