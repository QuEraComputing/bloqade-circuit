# Squin

This crate defines squin as a Kirin Rust language with linear wires and registers.

A `Wire` names one qubit at one point in the program.
Each statement consumes its input wires and returns their next values.
A register is a tensor of wires, such as `Tensor[Wire; N]`.
`tensor.update` is the one way to reach an element of a register: it runs a graph on the selected elements and writes each yield back.

Every body is a dataflow graph, Kirin's `DiGraph`.
A kernel is one graph, and its yield is the return value.
A graph runs each node once the values that the node reads exist, so the text order of the nodes carries no meaning.

```text
stage @kernel fn @main() -> Int;

specialize @kernel fn @main() -> Int digraph ^main() {
  %a0 = alloc;
  %a1 = h %a0;
  %a2, %m = measure %a1;
  free %a2;
  %n = constant 0 -> Int;
  yield %n;
}
```

`measure` returns the next value of its wire and a `MeasurementResult`.
The wire orders the measurements of one qubit.
Two measurements of different qubits have no fixed order, so code reads each outcome by its result value.

`if`, `for` and `while` each own graphs.
A statement hands its operands to the ports of its graph in order.
Kirin lists the edge ports of a graph first and its capture ports after them.
An edge port carries a linear value or a value that a loop changes, and a capture carries a classical value that stays the same in every run.

```text
%b3 = if %one (%b2) then digraph ^fix(%q: Wire) {
  %q1 = x %q;
  yield %q1;
} else digraph ^keep(%q: Wire) {
  yield %q;
} -> Wire;
%r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: Int, %r: Tensor[Wire; 3]) {
  %r2 = tensor.update %r [(%k)] do digraph ^cell(%a0: Wire) {
    %a1 = h %a0;
    yield %a1;
  } -> Tensor[Wire; 3];
  yield %r2;
} -> Tensor[Wire; 3];
%d2 = while (%d1, %theta) do digraph ^attempt(%d: Wire) capture(%t: Float) {
  %anc = alloc;
  %a1 = h %anc;
  %a2 = rz(%t) %a1;
  %d3, %a3 = cx %d, %a2;
  %a4, %m = measure %a3;
  free %a4;
  %done = is_zero %m;
  yield %done, %d3;
} -> Wire;
```

Port 0 of a `for` graph receives the index.
A `while` runs its graph at least once, and the first yield is the stop flag.

A measurement of a neutral atom ends in one of three ways: the qubit is zero, the qubit is one, or the atom is lost.
`measure` returns a `MeasurementResult`, and `measure_register` returns an `Tensor[MeasurementResult; N]`.
`is_zero`, `is_one` and `is_lost` read a result as a `Bool`.
An `if` and a `while` take a `Bool` only, so each program states what a lost atom means.
Kirin's `kirin-bitwise` dialect gives `and`, `or`, `xor` and `not` on `Bool` and `Int`, and `shl` and `shr` on `Int`.

A `Tensor[T; 2, 3]` holds two rows of three elements of type `T`. The last axis varies fastest. An axis can have unknown length, written `?`.

A tensor of numbers, Boolean values or measurement results supports repeated reads. `tensor.new` takes its elements in row-major order. `tensor.get` and `tensor.set` take a flat index. `tensor.len` returns the total number of elements. A wire tensor uses `pack` or `alloc_register` for construction and `tensor.update` for element access. Measuring the whole tensor preserves its shape.

`tensor.update` runs a nested graph on selected elements of a tensor. Write one coordinate tuple per cell, such as `[(%row0, %col2), (%row1, %col0)]`. The tensor type supplies the dimensions. Each graph port receives one selected element in tuple order. Each yield replaces that cell in the result. Extra operands in parentheses after the cells become the edge ports after the cell ports, so a body can use an outside wire such as an ancilla. Each yield after the cell yields becomes an extra result after the tensor result: `%r1, %anc1 = tensor.update %r [(%i)] (%anc) do ... -> Tensor[Wire; 3], Wire;`. Coordinates must fit their axes and select distinct cells. One update can select cells from several tensors, such as `%a1, %b1 = tensor.update %a [(%i)], %b [(%j)] do ... -> Tensor[Wire; 4], Tensor[Wire; 4];`. The ports take the cells of the first tensor, then the cells of the next tensor, then the extra inputs, and the yields follow the same order. Each tensor has one result, in order, before the extra results. A tensor appears at most once in one update. An update of two or more cells of one wire tensor needs constant coordinates, because the compiler cannot prove that two run-time cells differ. An update that selects one cell in total can use run-time coordinates, such as a loop index. ppvm then reads the qubit index of the cell from a register table, and the body must yield that qubit back to the cell. The Bell circuit in `tests/kernels/grid_pair.kirin` selects cells `(0, 2)` and `(1, 0)` from a two by three tensor.

The example in [tensor.kirin](tests/kernels/tensor.kirin) flips the wire at row 1, column 0 through a one-cell update.

`tensor.offset (2, 3) (%row, %column)` converts coordinates to a flat index, which `tensor.get` and `tensor.set` read on a classical tensor. The instruction takes one integer per axis and requires known axis lengths. An out-of-bounds coordinate gives the element count, which lies past the last valid index.

Rust builders use `TensorType<T>` for the shape and element type. Squin uses `Element` for its scalar elements. A wire tensor is linear, so each graph must consume it once.

The gates are `x`, `y`, `z`, `h`, `s`, `s_dag`, `t`, `t_dag`, `sqrt_x`, `sqrt_x_dag`, `sqrt_y`, `sqrt_y_dag`, `rx`, `ry`, `rz`, `u3`, `phased_xz`, `cx`, `cy`, `cz`, `swap` and `ccz`.
Angles are in turns, so an angle of 0.5 is a rotation by pi.

## Noise

The noise dialect adds random errors that act on wires like gates. Each probability is an `f64` from 0 to 1.

```text
%q1 = depolarize(%p) %q0;
%a1, %b1 = depolarize2(%p) %a0, %b0;
%q2 = pauli_channel(%px, %py, %pz) %q1;
%q3 = qubit_loss(%p) %q2;
%a2, %b2 = pauli_channel2(%ix, %iy, ..., %zz) %a1, %b1;
%q4 = qubit_leakage(%p0, %p1) %q3;
%a3, %b3 = correlated_loss(%p) %a2, %b2 -> Wire, Wire;
```

`rewrite::passes::add_noise(&mut program, stage, NoiseModel { one_qubit, two_qubit })` adds `depolarize2` after each two-qubit gate and `depolarize` on each qubit of every other gate.
ppvm writes each channel as one instruction: `depolarize`, `depolarize2`, `paulierror`, `twoqubitpaulierror`, `loss`, `leakage` and `correlatedloss`.
ppvm has no correlated loss of three or more atoms, so the emitter rejects it.

## Calls and tuples

A kernel can return several values.
Its signature names them as a tuple, and its graph yields one value for each element.
A `call.named` requires one live specialization of its callee in the same stage. The call has one result for each return element.
No value has a tuple type, so each wire of a call stays its own linear value.

```text
stage @kernel fn @prepare(Wire) -> (Wire, MeasurementResult);

specialize @kernel fn @prepare(Wire) -> (Wire, MeasurementResult) digraph ^prepare(%q: Wire) {
  %a = alloc;
  %q1 = h %q;
  %q2, %a1 = cx %q1, %a;
  %a2, %m = measure %a1;
  free %a2;
  yield %q2, %m;
}

%q1, %m1 = call.named @prepare(%q0) -> Wire, MeasurementResult;
```

`verify::calls(&program, "kernel")` checks each call against the signature of its callee and rejects a kernel that reaches itself through its calls.
`rewrite::inline::inline(&mut program, "kernel")` replaces each call by a copy of the callee graph and redefines the kernel.
The address analysis and ppvm give each qubit one index for each statement, so they need a kernel without calls and ask you to inline first.

## Language and stage

The language `Squin` holds every statement of this README.
A `stage @kernel` holds `Squin`, and `squin::Program` is a Kirin pipeline of that stage.
The verifier, the passes and the emitters read `Squin` directly. `Squin::kernel`, `Squin::call` and `Squin::integer_constant` answer their questions about one statement.

## Use

The crate is a library. Rust code parses a program into a Kirin pipeline and calls the squin passes:

```rust
let mut program = squin::Program::new();
program.parse(text)?;
let stage = program.stage_by_name("kernel").unwrap();
let kernel = program.stage(stage).and_then(squin::SquinStage::squin).unwrap();
squin::verify(kernel)?;
squin::rewrite::passes::optimize(&mut program, stage)?;
let ppvm = squin::emit::ppvm::emit(&program, "kernel", "main")?;
```

## Rust examples

- `bell` parses, verifies, optimizes and emits the Bell circuit as ppvm text.
- `build_bell` builds a Bell kernel through the generated statement constructors.
- `noisy_grover` adds depolarizing noise to the Grover search for six probabilities and prints how often ppvm still finds the item: `noisy_grover [SHOTS]` with the `ppvm` feature.
- `grover` runs a three-qubit Grover search with `ccz` on ppvm and prints the outcome counts: `grover [SHOTS]` with the `ppvm` feature.
- `emit` verifies a `.kirin` file and writes ppvm text, an SVG picture, or both: `emit FILE [--sst OUT.sst] [--svg OUT.svg] [--full] [--inline]`.
- `passes` runs one rewrite pass and counts the nodes of each graph.
- `tour` shows, verifies, optimizes and emits the kernels in `demo/`.
- `types` shows the type lattice and the constant types.
- `verify_invalid` reads the report of the verifier for a wire with two uses.

```sh
nix develop -c cargo run -p squin --example bell
```

## Modules

| Module | Responsibility | Start here |
| --- | --- | --- |
| `ir` | What a program is: the types, the statements of each dialect, the `Squin` language and the stage. | `src/ir/mod.rs` |
| `verify` | The verifier: the type rule of each statement, the scope rule and the use count of each graph. | `src/verify/mod.rs` |
| `rewrite` | Rewrite rules as Kirin `#[rewrite_rule]` patterns, the passes that run them, and the inline pass. | `src/rewrite/mod.rs` |
| `analysis` | The forward rule of each statement on Kirin's sparse forward engine, and the address analysis. | `src/analysis/mod.rs` |
| `emit` | The ppvm emitter and the Graphviz pictures. | `src/emit/mod.rs` |

```text
src/
  ir/
    types/         SquinType, Element, Length, Scalar and their text form
    traits.rs      Threads, which follows a qubit through a statement
    dialects/      kernel.rs, control.rs, qubit.rs, register/, gate/, measurement.rs, tensor/
    language.rs    the Squin language and its statement questions
    stage.rs       SquinStage and Program
    query.rs       questions about the kernels, graphs and names of a stage
  verify/
    typing/        Typed and the type rules: one file per dialect
    scope.rs  linearity.rs
  rewrite/
    rules/         the cancel and merge rules as Kirin #[rewrite_rule] patterns
    passes/        cancel_gates, merge_rotations, simplify, fold_phases, optimize
    inline/        the inline pass, which copies each callee graph in place of its call
  analysis/
    semantics/     the ForwardEval rule of each squin statement, and the frames of if, for and while
    address/       the Address domain and the address analysis
  emit/
    ppvm/          the ppvm emitter: the PpvmEmitter engine, its slots and branches, and one rule file per dialect group
    dot/           the Graphviz emitter, with a simple view and a full view
    qubits.rs      the qubit index pool of the ppvm emitter
```

`ir` holds definitions only, and it imports no other module.
The module that asks a question owns the trait and the answers.
`verify` owns `Typed`, and `analysis` owns the `ForwardEval` rules of the squin statements.
`ir::traits` keeps `Threads`, because the verifier, the rewrites and the analyses all read it.
`verify`, `rewrite` and `analysis` import only `ir`. `emit` imports `analysis` and `verify`.

Another language can wrap the squin dialects next to its own statements, as `tests/composition.rs` shows.
Its type must be `SquinType`, because every statement of one Kirin language shares one type.

## Analysis

`analysis` runs squin programs on Kirin's sparse forward engine.
Each squin statement has a `ForwardEval` rule that is generic over the value domain through `QuantumValue`.
Kirin's own dialects supply the rules for constants, arithmetic, comparisons and bitwise statements.
The engine enters a kernel graph through its call.
An `if` pushes a `BranchFrame`, a `for` pushes a `CountedFrame`, and a `while` pushes a `WhileFrame`, and each frame runs graph frames.
The `CountedFrame` joins the entry facts of each new run into the entry facts of the runs before, until they stop changing.
The index is a constant on the first run and `Top` after it, so the cell of an update at the loop index has no fixed qubit.

`analysis::address` finds the qubit that each wire carries.
`address::analyze(&program, "kernel", "main")` returns an `Addresses` value, and `addresses.of(value)` returns the fact of one SSA value.
A qubit is named by the statement that allocates it and its position there, so a rerun of the statement gives the same name.
A `tensor.update` gives each port the qubit of its cell and puts the qubit of each yield back at that cell, so a yield in another order moves the qubits. At coordinates known only at run time, ppvm rejects a body that yields another wire to its cell.

## Emission

Each emitter is a Kirin interpreter with its own semantic key: `EmitPpvm` and `EmitDot`.
Each statement has an `Interpretable<Engine, Key>` rule, and the derived `Interpretable` of the language enums dispatches to it.
Each emitter walks a graph in dependency order, and the order among independent nodes follows the program text.
A rule that owns a graph walks that graph once, so a loop graph appears once in the output.

`emit::ppvm::emit` writes a `Squin` kernel as `.sst` source text for [ppvm](https://github.com/QuEraComputing/ppvm), QuEra's circuit simulator.
ppvm runs programs on vihaco, a stack machine with a `cpu` component and a `circuit` component.
A gate pushes its qubit indices, then its angles, and runs one `circuit::circuit` instruction.
A squin angle is in turns and ppvm reads radians, so the emitter multiplies each angle by `tau` before the rotation.
`measure` stores its outcome in a local slot as a `u32`: 0 for zero, 1 for one and 2 for a lost atom.
An `if`, a `for` and a `while` become CPU labels and branches, so a program can branch on a measurement and loop until success.
ppvm has no `cy`, so the emitter writes `s_adj`, `cnot` and `s` on the target.
An allocation in a loop resets its qubit, because the index holds the state of the previous run.
A one-cell `tensor.update` at coordinates known only at run time, such as a loop index, reads the qubit index of its cell from a register table.
Each statement marks its first instruction with a `//` comment that shows the statement on one line, with nested graphs as `{...}`.
With the cargo feature `ppvm`, `emit::ppvm::bytecode` turns the text into `.ssb` bytecode through ppvm's own encoder.

`emit::dot::emit` draws a kernel as a Graphviz `digraph`, with one nested box for each nested graph.
`View::Simple` draws the gates, the allocations, the measurements and the boxes.
It folds constants and classical expressions into the labels, such as `rz(0.25)` and `if m = 1`, and it shows an updated element as `h r[i]`.
`View::Full` draws every statement, port and yield, and it labels each edge with the SSA name of its value.
A wire is blue, a register is purple, and a classical value is gray.
The emitter skips the verifier, so it also draws a program that breaks a rule.

```sh
nix shell nixpkgs#graphviz -c nix develop -c cargo run -q -p squin --example emit -- crates/squin/examples/rz_injection.kirin --svg rz.svg --sst rz.sst
```

## Statement traits

- `ir::traits::Threads` tells which result continues which linear operand.
- `verify::Typed` checks the types of the operands and the results.
- `Interpretable<I, Key>` from Kirin gives the rule of the statement for one semantic key: `ForwardEval` for the analyses, and `EmitPpvm` and `EmitDot` for the emitters.

A gate family holds one struct with a name field, such as `Pauli { name: PauliName }` for `x`, `y` and `z`.
The format starts with the name, so the text of every gate stays its keyword.
`rewrite::rules::ops` gives each gate name a constructor, such as `Pauli::new_x`, so a rewrite pattern `op![Pauli::x(w)]` matches `x` only.

## Reading order

1. Read `src/ir/language.rs` to see the dialects that the language combines.
2. Read `src/ir/dialects/qubit.rs`, then `src/verify/typing/qubit.rs` and `src/analysis/semantics/qubit.rs`, to follow one dialect through the layers.
3. Read `src/rewrite/rules/cancel.rs` to see how a Kirin rewrite pattern reconnects wires. Kirin's `RewriteDriver` then erases the gates that nothing reads.
4. Read `src/rewrite/inline/mod.rs` to see how a pass rebuilds a kernel graph.
5. Read `src/analysis/address/mod.rs` and `src/emit/ppvm/rules/qubit.rs` to follow a program from facts to a ppvm program.

## Verifier rules

`verify` reports each `Violation` with its `Rule`. Each rule reads one graph at a time.

- `Scope`: a graph reads only its ports, its captures and the results of its own nodes, and its nodes read each other in no cycle. The verifier checks this rule before the others.
- `Type`: each operand and result has the type that its statement needs. An update of two or more wire cells needs constant coordinates. A loop has one result for each edge port that its graph carries.
- `SingleUse`: each wire and register of a graph has exactly one use in that graph.
- `Capture`: a capture holds a classical value, and the kernel graph has no capture.
- `Call`: `verify::calls` reports recursion and calls whose name identifies zero or several live kernel specializations. It reports a wrong argument or result as `Type` or `Arity`.

The verifier checks linear values only by their use count.
It does not follow a qubit through a loop or a register.
Float literals must have finite values.

## Build

The workspace pins Kirin to commit `04187fb70508bf24b57e740a78b3edae1a200488` on the `rust` branch of `QuEraComputing/kirin`.
Kirin requires Rust 1.98 or later.
The Nix development shell supplies a compatible compiler, Cargo, rustfmt, and Clippy.

Run these commands from the repository root:

```sh
nix develop -c cargo test --workspace
nix develop -c cargo test -p squin --features ppvm,serde
nix develop -c cargo clippy -p squin --all-targets --features ppvm,serde -- -D warnings
nix develop -c cargo fmt --all --check
```
