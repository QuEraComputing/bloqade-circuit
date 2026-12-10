# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

import math
from typing import Any

from kirin import interp
from kirin.dialects import ilist

from bloqade.squin import gate

from ..qubit import GeneralizedTableauQubit
from .._interp import GeneralizedTableauInterpreter


def _turns_to_radian(turns: float):
    return 2 * turns * math.pi


_SQRT_MAP = {
    "sqrtx": "sqrt_x",
    "sqrty": "sqrt_y",
}


@gate.dialect.register(key="generalized_tableau")
class GateMethods(interp.MethodTable):
    """Apply squin gates to the tableau.

    Rotation angles arrive in turns and are converted to radians.
    """

    @interp.impl(gate.stmts.X)
    @interp.impl(gate.stmts.Y)
    @interp.impl(gate.stmts.Z)
    @interp.impl(gate.stmts.H)
    def single_qubit_gate(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.X | gate.stmts.Y | gate.stmts.Z | gate.stmts.H,
    ):
        """Apply X, Y, Z or H to each qubit."""
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        method = getattr(interp_.backend, stmt.name.lower())
        for qbit in qubits:
            method(qbit.addr)

    @interp.impl(gate.stmts.S)
    @interp.impl(gate.stmts.T)
    @interp.impl(gate.stmts.SqrtX)
    @interp.impl(gate.stmts.SqrtY)
    def single_qubit_nh_gate(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.S | gate.stmts.T | gate.stmts.SqrtX | gate.stmts.SqrtY,
    ):
        """Apply S, T, SqrtX or SqrtY, or their adjoints, to each qubit."""
        method_name = stmt.name.lower()
        method_name = _SQRT_MAP.get(method_name, method_name)

        if stmt.adjoint:
            method_name += "_dag"

        method = getattr(interp_.backend, method_name)
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        for qbit in qubits:
            method(qbit.addr)

    @interp.impl(gate.stmts.Rx)
    @interp.impl(gate.stmts.Ry)
    @interp.impl(gate.stmts.Rz)
    def rot(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.Rx | gate.stmts.Ry | gate.stmts.Rz,
    ):
        """Apply Rx, Ry or Rz to each qubit."""
        method = getattr(interp_.backend, stmt.name.lower())

        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        angle = _turns_to_radian(frame.get(stmt.angle))

        for qbit in qubits:
            method(qbit.addr, theta=angle)

    @interp.impl(gate.stmts.CX)
    @interp.impl(gate.stmts.CY)
    @interp.impl(gate.stmts.CZ)
    def control(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.CX | gate.stmts.CY | gate.stmts.CZ,
    ):
        """Apply CX, CY or CZ to each control and target pair."""
        method_name = stmt.name.lower()
        if method_name == "cx":
            method_name = "cnot"

        method = getattr(interp_.backend, method_name)

        controls: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.controls)
        targets: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.targets)

        if len(controls) != len(targets):
            raise RuntimeError(
                f"Found {len(controls)} controls but {len(targets)} targets "
                f"when trying to evaluate {stmt}."
            )

        for ctrl, target in zip(controls, targets):
            method(ctrl.addr, target.addr)

    @interp.impl(gate.stmts.CCZ)
    def ccz(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.CCZ,
    ):
        """Apply CCZ using seven T/T-adjoint gates and six CNOTs."""
        controls1: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.controls1)
        controls2: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.controls2)
        targets: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.targets)
        backend = interp_.backend

        if not len(controls1) == len(controls2) == len(targets):
            raise RuntimeError(
                f"Found {len(controls1)} and {len(controls2)} controls but "
                f"{len(targets)} targets when trying to evaluate {stmt}."
            )

        for control1, control2, target in zip(controls1, controls2, targets):
            a, b, c = control1.addr, control2.addr, target.addr
            if any(backend.is_lost(q) or backend.is_leaked(q) for q in (a, b, c)):
                continue
            # 4abc = a + b + c - (a^b) - (a^c) - (b^c) + (a^b^c).
            backend.t(a, b, c)
            backend.cnot(a, b)
            backend.t_dag(b)
            backend.cnot(a, b)
            backend.cnot(a, c)
            backend.t_dag(c)
            backend.cnot(b, c)
            backend.t(c)
            backend.cnot(a, c)
            backend.t_dag(c)
            backend.cnot(b, c)

    @interp.impl(gate.stmts.Swap)
    def swap(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.Swap,
    ):
        """Swap each pair of qubits with three CNOTs.

        Pairs with a lost or leaked qubit are left unchanged.
        """
        qubits1: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits1)
        qubits2: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits2)
        backend = interp_.backend

        if len(qubits1) != len(qubits2):
            raise RuntimeError(
                f"Found {len(qubits1)} and {len(qubits2)} qubits "
                f"when trying to evaluate {stmt}."
            )

        for qbit1, qbit2 in zip(qubits1, qubits2):
            a, b = qbit1.addr, qbit2.addr
            if any(backend.is_lost(q) or backend.is_leaked(q) for q in (a, b)):
                continue
            backend.cnot(a, b)
            backend.cnot(b, a)
            backend.cnot(a, b)

    @interp.impl(gate.stmts.U3)
    def u3(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.U3,
    ):
        """Apply U3 to each qubit."""
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        theta = _turns_to_radian(frame.get(stmt.theta))
        phi = _turns_to_radian(frame.get(stmt.phi))
        lam = _turns_to_radian(frame.get(stmt.lam))

        for qbit in qubits:
            interp_.backend.u3(qbit.addr, theta, phi, lam)

    @interp.impl(gate.stmts.PhasedXZ)
    def phased_xz(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: gate.stmts.PhasedXZ,
    ):
        """Apply PhasedXZ to each qubit as Rz, Rx, Rz rotations."""
        x_exponent = frame.get(stmt.x_exponent)
        z_exponent = frame.get(stmt.z_exponent)
        axis_phase_exponent = frame.get(stmt.axis_phase_exponent)
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)

        angle_rz_pre = -axis_phase_exponent * math.pi * 2
        angle_rx = x_exponent * math.pi * 2
        angle_rz_post = (axis_phase_exponent + z_exponent) * math.pi * 2

        for qbit in qubits:
            interp_.backend.rz(qbit.addr, theta=angle_rz_pre)
            interp_.backend.rx(qbit.addr, theta=angle_rx)
            interp_.backend.rz(qbit.addr, theta=angle_rz_post)
