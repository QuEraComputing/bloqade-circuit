from kirin import ir, types, lowering
from kirin.decl import info, statement

from .._dialect import dialect


@statement
class Measurement(ir.Statement):
    """Base statement for single- and two-qubit Pauli measurements."""

    name = "measurement"
    traits = frozenset({lowering.FromPythonCall()})
    p: ir.SSAValue = info.argument(types.Float)
    """probability of noise introduced by measurement. For example 0.01 means 1% the measurement will be flipped"""
    targets: tuple[ir.SSAValue, ...] = info.argument(types.Int)
    inverted: tuple[bool, ...] = info.attribute(default=())
    """per-target flags marking inverted results (stim `!q`); empty means none are inverted"""

    def check(self) -> None:
        """Check that `inverted` is empty or has one flag per target."""
        if self.inverted and len(self.inverted) != len(self.targets):
            raise ValueError(
                f"{self.name}: got {len(self.inverted)} inversion flags "
                f"for {len(self.targets)} targets"
            )


# 1Q measurements
@statement(dialect=dialect)
class MZ(Measurement):
    """Measure qubits in the Z basis."""

    name = "MZ"


@statement(dialect=dialect)
class MY(Measurement):
    """Measure qubits in the Y basis."""

    name = "MY"


@statement(dialect=dialect)
class MX(Measurement):
    """Measure qubits in the X basis."""

    name = "MX"


# Pair measurements
@statement(dialect=dialect)
class MZZ(Measurement):
    """Measure the ZZ parity of qubit pairs."""

    name = "MZZ"


@statement(dialect=dialect)
class MYY(Measurement):
    """Measure the YY parity of qubit pairs."""

    name = "MYY"


@statement(dialect=dialect)
class MXX(Measurement):
    """Measure the XX parity of qubit pairs."""

    name = "MXX"
