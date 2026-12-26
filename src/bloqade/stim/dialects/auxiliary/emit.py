from kirin.interp import MethodTable, impl

from bloqade.stim.emit.stim_str import EmitStimMain, EmitStimFrame

from . import stmts
from ._dialect import dialect


@dialect.register(key="emit.stim")
class EmitStimAuxMethods(MethodTable):
    """Emit Stim text for constants, targets and annotations."""

    @impl(stmts.ConstInt)
    def const_int(self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.ConstInt):
        """Format an integer literal."""

        out: str = f"{stmt.value}"

        return (out,)

    @impl(stmts.ConstFloat)
    def const_float(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.ConstFloat
    ):
        """Format a float without changing its value when Stim reads it back."""

        out: str = f"{stmt.value:.8f}"
        # Keep existing output when it preserves the numeric value.
        if float(out) != stmt.value:
            out = repr(float(stmt.value))

        return (out,)

    @impl(stmts.ConstBool)
    def const_bool(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.ConstBool
    ):
        """Return the inversion prefix for a flipped target."""
        out: str = "!" if stmt.value else ""

        return (out,)

    @impl(stmts.ConstStr)
    def const_str(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.ConstBool
    ):
        """Return the string literal unchanged."""

        return (stmt.value,)

    @impl(stmts.Neg)
    def neg(self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.Neg):
        """Prefix the operand with a minus sign."""

        operand: str = frame.get(stmt.operand)

        return ("-" + operand,)

    @impl(stmts.GetRecord)
    def get_rec(self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.GetRecord):
        """Format a measurement record target."""

        id: str = frame.get(stmt.id)
        out: str = f"rec[{id}]"

        return (out,)

    @impl(stmts.Tick)
    def tick(self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.Tick):
        """Write a tick separating circuit layers."""

        frame.write_line("TICK")

        return ()

    @impl(stmts.Detector)
    def detector(self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.Detector):
        """Write a detector with its optional coordinates and record targets."""

        coords: tuple[str, ...] = frame.get_values(stmt.coord)
        targets: tuple[str, ...] = frame.get_values(stmt.targets)

        coord_str: str = ", ".join(coords)
        target_str: str = " ".join(targets)
        if len(coords):
            frame.write_line(f"DETECTOR({coord_str}) {target_str}")
        else:
            frame.write_line(f"DETECTOR {target_str}")
        return ()

    @impl(stmts.ObservableInclude)
    def obs_include(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.ObservableInclude
    ):
        """Write the observable index and its record targets."""

        idx: str = frame.get(stmt.idx)
        targets: tuple[str, ...] = frame.get_values(stmt.targets)

        target_str: str = " ".join(targets)
        frame.write_line(f"OBSERVABLE_INCLUDE({idx}) {target_str}")

        return ()

    @impl(stmts.NewPauliString)
    def new_paulistr(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.NewPauliString
    ):
        """Join signed Pauli targets into a product."""

        string: tuple[str, ...] = frame.get_values(stmt.string)
        flipped: tuple[str, ...] = frame.get_values(stmt.flipped)
        targets: tuple[str, ...] = frame.get_values(stmt.targets)

        out = "*".join(
            f"{flp}{base}{tgt}" for flp, base, tgt in zip(flipped, string, targets)
        )

        return (out,)

    @impl(stmts.QubitCoordinates)
    def qubit_coordinates(
        self, emit: EmitStimMain, frame: EmitStimFrame, stmt: stmts.QubitCoordinates
    ):
        """Write the coordinates for a qubit."""

        coords: tuple[str, ...] = frame.get_values(stmt.coord)
        target: str = frame.get(stmt.target)

        coord_str: str = ", ".join(coords)
        frame.write_line(f"QUBIT_COORDS({coord_str}) {target}")

        return ()
