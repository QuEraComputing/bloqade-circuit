"""No-cloning method table for the native gate dialect.

After `SquinToNative` and `AggressiveUnroll`, a kernel holds only native `R`, `Rz`
and `CZ` gates. These impls let `FlatKernelNoCloningValidation` report a native
gate that names the same qubit more than once.
"""

from kirin import ir, interp
from kirin.lattice import EmptyLattice
from kirin.analysis import ForwardFrame

from bloqade.native.dialects import gate
from bloqade.analysis.address.lattice import AddressReg
from bloqade.analysis.validation.simple_nocloning import _FlatKernelNoCloningAnalysis


def _report_repeated_qubits(
    interp_: _FlatKernelNoCloningAnalysis,
    stmt: ir.Statement,
    *registers: ir.SSAValue,
) -> None:
    """Report `stmt` if its `registers`, taken together, repeat a qubit.

    The registers form one combined list, as in the squin `ControlledGate` impl:
    a qubit repeated within one register and a qubit shared between two are the
    same violation. A register that `AddressAnalysis` could not resolve, such as
    a kernel argument, cannot be judged, so the statement is skipped.
    """
    # `run` computes the address frame before any impl fires. If the analysis
    # were driven some other way, a silent return here would pass every gate,
    # so fail loudly instead.
    assert interp_._address_frame is not None, "address analysis has not run"

    addrs: list[int] = []
    for register in registers:
        reg = interp_._address_frame.get(register)
        if not isinstance(reg, AddressReg):
            return
        addrs.extend(reg.data)

    if len(addrs) != len(set(addrs)):
        interp_.collect_errors(stmt, addrs)


@gate.dialect.register(key="validate.nocloning.flatkernel")
class _NativeGateMethods(interp.MethodTable):
    @interp.impl(gate.stmts.R)
    @interp.impl(gate.stmts.Rz)
    def single_qubit_gate(
        self,
        interp_: _FlatKernelNoCloningAnalysis,
        frame: ForwardFrame[EmptyLattice],
        stmt: gate.stmts.R | gate.stmts.Rz,
    ):
        _report_repeated_qubits(interp_, stmt, stmt.qubits)

    @interp.impl(gate.stmts.CZ)
    def cz(
        self,
        interp_: _FlatKernelNoCloningAnalysis,
        frame: ForwardFrame[EmptyLattice],
        stmt: gate.stmts.CZ,
    ):
        _report_repeated_qubits(interp_, stmt, stmt.controls, stmt.targets)
