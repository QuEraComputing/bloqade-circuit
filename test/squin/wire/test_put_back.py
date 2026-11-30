"""Check that a qubit put back at its own index converts to the same register list."""

from kirin import ir, types
from kirin.dialects import py, scf, func

from bloqade.squin.wire import RegisterType, stmts, kernel
from bloqade.squin.passes.wire_to_squin import WireToSquin


def branch_put_back() -> ir.Method:
    """Build an in-out function whose one branch takes element 0 and puts it back."""
    block = ir.Block(argtypes=(types.Any, RegisterType, types.Bool))
    register, flag = block.args[1:]
    zero = py.Constant(0)
    taken = stmts.Take(register, zero.result)
    back = stmts.Put(taken.register_out, zero.result, taken.wire)
    then = ir.Block(
        [zero, taken, back, scf.Yield(back.register_out)], argtypes=(types.Bool,)
    )
    otherwise = ir.Block([scf.Yield(register)], argtypes=(types.Bool,))
    branch = scf.IfElse(flag, ir.Region(then), ir.Region(otherwise))
    block.stmts.extend([branch, func.Return(branch.results[0])])
    return ir.Method(
        dialects=kernel,
        code=func.Function(
            sym_name="branch_put_back",
            body=ir.Region(block),
            signature=func.Signature(
                inputs=(RegisterType, types.Bool), output=RegisterType
            ),
        ),
    )


def test_a_branch_that_puts_a_qubit_back_yields_the_outer_register():
    restored = WireToSquin().emit(branch_put_back())
    assert not any(isinstance(node, py.Add) for node in restored.code.walk())
