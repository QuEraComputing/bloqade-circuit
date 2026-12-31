import json

from kirin import rewrite
from kirin.dialects.scf.scf2cf import ScfToCfRule

from bloqade import qubit, squin, native
from bloqade.types import Qubit, Register
from bloqade.visual._circuit import describe_circuit


def gates(nodes):
    return [(n["name"], n["wires"]) for n in nodes if n["kind"] == "gate"]


def test_wire_order_broadcast_and_readout():
    @squin.kernel
    def layers():
        q = squin.qalloc(4)
        squin.h(q[0])
        squin.h(q[2])
        squin.broadcast.cx([q[0], q[2]], [q[1], q[3]])
        return squin.broadcast.measure(q)

    before = list(layers.callable_region.walk())
    data = describe_circuit(layers)
    assert data["warnings"] == []
    assert data["wires"] == ["q0", "q1", "q2", "q3"]
    assert gates(data["nodes"]) == [
        ("H", [0]),
        ("H", [2]),
        ("CX", [0, 1]),
        ("CX", [2, 3]),
        *(("Measure", [i]) for i in range(4)),
    ]
    assert json.loads(json.dumps(data, allow_nan=False)) == data
    assert list(layers.callable_region.walk()) == before


def test_nonstandard_gate_group_and_forwarded_args():
    @native.kernel
    def entangle(q: Qubit, other: Qubit):
        native.cz(other, q)
        native.rz(1.0, q)

    @native.kernel
    def caller():
        q = qubit.qalloc(3)
        entangle(q[0], q[2])
        entangle(q[1], q[0])

    data = describe_circuit(caller)
    assert data["warnings"] == []
    first, second = data["nodes"]
    assert first["kind"] == "call"
    assert first["name"] == "entangle"
    assert first["wires"] == [0, 2]
    assert gates(first["body"]) == [("CZ", [2, 0]), ("Rz", [0])]
    assert gates(second["body"]) == [("CZ", [0, 1]), ("Rz", [1])]
    assert gates(describe_circuit(entangle)["nodes"]) == [("CZ", [1, 0]), ("Rz", [0])]


def test_measurement_feedback_and_nested_decisions():
    @squin.kernel
    def feedback(flag: bool):
        q = squin.qalloc(3)
        if squin.is_one(squin.measure(q[0])):
            if flag:
                squin.x(q[1])
            else:
                squin.z(q[2])
        squin.h(q[0])

    data = describe_circuit(feedback)
    assert not data["warnings"]
    measure, branch, final = data["nodes"]
    assert measure["result"] in branch["label"]
    assert branch["else"] == []
    (inner,) = branch["then"]
    assert inner["label"] == "flag"
    assert gates(inner["then"]) == [("X", [1])]
    assert gates(inner["else"]) == [("Z", [2])]
    assert final["name"] == "H"


def test_structural_paths_remain_linear():
    @squin.kernel
    def many(flag: bool):
        q = squin.qalloc(1)
        for _ in range(25):
            if flag:
                squin.x(q[0])
            else:
                squin.y(q[0])

    data = describe_circuit(many)
    (loop,) = data["nodes"]
    assert loop["count"] == 25
    assert "iterations" not in loop
    assert loop["body"][0]["kind"] == "if"
    assert gates(loop["body"][0]["else"]) == [("Y", [0])]


def test_loop_bindings_and_dynamic_count():
    @squin.kernel
    def chain(n: int):
        q = squin.qalloc(4)
        for i in range(3):
            squin.cx(q[i], q[i + 1])
        for _ in range(n):
            squin.reset(q[1])
        squin.x(q[3])

    data = describe_circuit(chain)
    indexed, symbolic, final = data["nodes"]
    assert indexed["count"] == 3
    assert "body" not in indexed
    assert [gates(layer) for layer in indexed["iterations"]] == [
        [("CX", [i, i + 1])] for i in range(3)
    ]
    assert symbolic["count"] is None
    assert gates(symbolic["body"]) == [("Reset", [1])]
    assert final["wires"] == [3]
    assert "unknown" in data["warnings"][0]


def test_unsupported_dynamic_register_and_symbolic_angle():
    @squin.kernel
    def rotate(q: Register, theta: float):
        squin.ry(theta, q[2])
        squin.broadcast.h(q)

    data = describe_circuit(rotate)
    assert data["wires"] == ["q[2]"]
    gate, note = data["nodes"]
    assert gate["name"] == "Ry"
    assert "theta" in gate["params"][0]
    assert note["kind"] == "note"
    assert "unresolved" in note["label"]


def test_follow_lowered_control_flow():
    @squin.kernel
    def branch(q: Qubit, flag: bool):
        if flag:
            squin.x(q)
        else:
            squin.y(q)
        squin.z(q)

    rewrite.Walk(ScfToCfRule()).rewrite(branch.code)
    data = describe_circuit(branch)
    assert not data["warnings"]
    (decision,) = data["nodes"]
    assert gates(decision["then"]) == [("X", [0]), ("Z", [0])]
    assert gates(decision["else"]) == [("Y", [0]), ("Z", [0])]


def test_bad_wire_is_not_silently_drawn():
    @squin.kernel
    def invalid():
        q = squin.qalloc(2)
        squin.cx(q[0], q[0])
        squin.h(q[5])

    data = describe_circuit(invalid)
    assert not gates(data["nodes"])
    assert any("more than once" in warning for warning in data["warnings"])
    assert any("outside" in warning for warning in data["warnings"])


def test_preview_limits_are_explicit():
    @squin.kernel
    def too_many():
        q = squin.qalloc(1)
        for _ in range(10_000):
            squin.h(q[0])

    data = describe_circuit(too_many)
    assert data["nodes"][0]["kind"] == "note"
    assert "iteration" in data["warnings"][0]


def test_branch_with_quantum_result_routes_the_suffix_per_arm():
    @squin.kernel
    def choose(flag: bool):
        q = squin.qalloc(2)
        if flag:
            target = q[0]
        else:
            target = q[1]
        squin.h(target)

    data = describe_circuit(choose)
    (choice,) = data["nodes"]
    assert not data["warnings"]
    assert gates(choice["then"]) == [("H", [0])]
    assert gates(choice["else"]) == [("H", [1])]


def test_known_loop_index_folds_a_numeric_condition():
    @squin.kernel
    def alternate(q: Qubit):
        for i in range(3):
            if i % 2 == 0:
                squin.x(q)
            else:
                squin.h(q)

    (loop,) = describe_circuit(alternate)["nodes"]
    assert [gates(layer) for layer in loop["iterations"]] == [
        [("X", [0])],
        [("H", [0])],
        [("X", [0])],
    ]


def test_three_wire_gate_adjoints_and_reverse_slice():
    @squin.kernel
    def reverse():
        q = squin.qalloc(3)
        squin.ccz(q[0], q[1], q[2])
        squin.t_adj(q[-1])
        squin.broadcast.x(q[::-1])

    data = describe_circuit(reverse)
    assert gates(data["nodes"]) == [
        ("CCZ", [0, 1, 2]),
        ("T†", [2]),
        ("X", [2]),
        ("X", [1]),
        ("X", [0]),
    ]


def test_runtime_object_with_a_familiar_name_is_not_a_builtin():
    @squin.kernel
    def h(q: Qubit):
        squin.z(q)

    @squin.kernel
    def caller(q: Qubit):
        h(q)

    (call,) = describe_circuit(caller)["nodes"]
    assert call["kind"] == "call"
    assert gates(call["body"]) == [("Z", [0])]


def test_unknown_allocation_shows_explicitly_indexed_wires():
    @squin.kernel
    def dynamic(n: int):
        q = squin.qalloc(n)
        squin.x(q[3])
        squin.h(q[3])

    data = describe_circuit(dynamic)
    assert data["wires"] == ["q0[3]"]
    assert gates(data["nodes"]) == [("X", [0]), ("H", [0])]
    assert "unknown" in data["warnings"][0]


def test_noise_channel_reports_unsupported_effect():
    @squin.kernel
    def noisy(q: Qubit):
        squin.depolarize(0.1, q)
        squin.h(q)

    data = describe_circuit(noisy)
    assert data["nodes"][0]["kind"] == "note"
    assert "Depolarize" in data["warnings"][0]
    assert gates(data["nodes"]) == [("H", [0])]
