"""Guarded sampling for a full, terminal SQUIN measurement."""

from typing import Any
from collections import Counter
from dataclasses import field, dataclass

from kirin import ir, interp
from kirin.dialects import py, scf, func, ilist
from kirin.dialects.ilist.stmts import Range

from bloqade import squin
from bloqade.pyqrack.reg import PyQrackQubit, MeasurementResultValue
from bloqade.pyqrack.base import StackMemory, PyQrackInterpreter, _default_pyqrack_args


def terminal_measurement(kernel: ir.Method) -> func.Invoke | None:
    """Recognize only known deterministic operations before a direct return."""
    if kernel.dialects is not squin.kernel or len(kernel.callable_region.blocks) != 1:
        return None
    ret = kernel.callable_region.blocks[0].last_stmt
    if not isinstance(ret, func.Return):
        return None
    measure = ret.prev_stmt
    if not (
        isinstance(measure, func.Invoke)
        and measure.callee is squin.broadcast.measure
        and ret.value is measure.result
    ):
        return None

    gates = (
        squin.h,
        squin.x,
        squin.cx,
        squin.rx,
        squin.ry,
        squin.rz,
        squin.broadcast.rx,
    )
    allocations = 0
    for stmt in kernel.code.walk():
        if stmt is kernel.code or stmt is ret or stmt is measure:
            continue
        if isinstance(stmt, func.Invoke):
            if stmt.callee is squin.qalloc:
                allocations += 1
            elif not any(stmt.callee is gate for gate in gates):
                return None
        elif isinstance(stmt, py.Constant):
            value = stmt.value
            if type(value) is ilist.IList and type(value.data) is range:
                continue
            if type(value) is not ir.PyAttr or type(value.data) not in (int, float):
                return None
        elif type(stmt) not in (Range, scf.For, scf.Yield, py.GetItem, py.Add):
            return None
    return measure if allocations == 1 else None


@dataclass
class TerminalSampler(PyQrackInterpreter[StackMemory]):
    """Sample before the last invocation, then let the final shot collapse normally."""

    terminal: func.Invoke = field(kw_only=True)
    shots: int = field(kw_only=True)
    counts: Counter[int] = field(init=False, default_factory=Counter)

    def frame_eval(self, frame: interp.Frame, node: ir.Statement):
        """Draw joint samples just before the known final measurement."""
        if node is self.terminal:
            qubits = frame.get(self.terminal.inputs[0])
            if self._full_register(qubits):
                self._sample()
        return super().frame_eval(frame, node)

    def _full_register(self, qubits: ilist.IList[PyQrackQubit, Any]) -> bool:
        return (
            callable(getattr(self.memory.sim_reg, "measure_shots", None))
            and len(qubits) == self.memory.total
            and all(
                q.is_active() and q.addr == i and q.sim_reg is self.memory.sim_reg
                for i, q in enumerate(qubits)
            )
        )

    def _sample(self):
        addresses = list(range(self.memory.total))
        remaining = self.shots - 1
        while remaining:
            size = min(remaining, 4096)
            samples = self.memory.sim_reg.measure_shots(addresses, size)
            if len(samples) != size:
                raise RuntimeError("Incorrect number of samples from PyQrack")
            self.counts.update(samples)
            self.global_measurement_id += size * len(addresses)
            remaining -= size

    def outcomes(self) -> Counter[tuple[MeasurementResultValue, ...]]:
        """Unpack the least significant bit as the first qubit in each tuple."""
        return Counter(
            {
                tuple(
                    MeasurementResultValue((bits >> i) & 1)
                    for i in range(self.memory.total)
                ): count
                for bits, count in self.counts.items()
            }
        )


def supports_sampling(memory: StackMemory) -> bool:
    """Restrict sampling to one packed word and default backend options."""
    options = _default_pyqrack_args()
    options["qubit_count"] = memory.total
    return 0 < memory.total <= 64 and memory.pyqrack_options == options
