# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

from typing import Any
from dataclasses import dataclass

from kirin import interp
from kirin.dialects import ilist

from ppvm import MeasurementResult
from bloqade import qubit
from bloqade.types import Qubit
from bloqade.decoders.dialects.annotate.types import MeasurementResultValue

from ._interp import GeneralizedTableauInterpreter


@dataclass
class GeneralizedTableauQubit(Qubit):
    """A qubit at index `addr` of the tableau."""

    addr: int


def _measurement_result_conversion(result: MeasurementResult):
    if result == MeasurementResult.ZERO:
        return MeasurementResultValue.Zero
    elif result == MeasurementResult.ONE:
        return MeasurementResultValue.One
    return MeasurementResultValue.Lost


_PREDICATE_VALUES = {
    qubit.stmts.IsZero: MeasurementResultValue.Zero,
    qubit.stmts.IsOne: MeasurementResultValue.One,
    qubit.stmts.IsLost: MeasurementResultValue.Lost,
}


@qubit.dialect.register(key="generalized_tableau")
class QubitMethods(interp.MethodTable):
    """Allocate, measure and reset qubits on the tableau."""

    @interp.impl(qubit.stmts.New)
    def new(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: qubit.stmts.New,
    ):
        """Allocate the next free tableau qubit."""
        addr = interp_.allocate_qubit()
        return (GeneralizedTableauQubit(addr),)

    @interp.impl(qubit.stmts.Measure)
    def measure(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: qubit.stmts.Measure,
    ):
        """Measure each qubit, returning `Zero`, `One` or `Lost`."""
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        results = [interp_.backend.measure(qbit.addr) for qbit in qubits]
        results_converted = ilist.IList(
            list(map(_measurement_result_conversion, results))
        )
        return (results_converted,)

    @interp.impl(qubit.stmts.IsZero)
    @interp.impl(qubit.stmts.IsOne)
    @interp.impl(qubit.stmts.IsLost)
    def is_value(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: qubit.stmts.IsZero | qubit.stmts.IsOne | qubit.stmts.IsLost,
    ):
        """Map each measurement to whether it is `Zero`, `One` or `Lost`."""
        value = _PREDICATE_VALUES[type(stmt)]
        measurements = frame.get(stmt.measurements)
        return (ilist.IList([result == value for result in measurements]),)

    @interp.impl(qubit.stmts.Reset)
    def reset(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: qubit.stmts.Reset,
    ):
        """Reset each qubit to |0>, returning lost and leaked qubits too."""
        qubits: ilist.IList[GeneralizedTableauQubit, Any] = frame.get(stmt.qubits)
        for qbit in qubits:
            interp_.backend.reset(qbit.addr)
