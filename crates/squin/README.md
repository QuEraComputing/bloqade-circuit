# Squin

This crate defines squin as a Kirin Rust language with linear qubits and registers.

A `Qubit` value names one qubit at one point in the program.
Each statement consumes its `Qubit` operands and returns their next values.
A register is an array of qubits, such as `Array[Qubit; 3]`.
`array.take` moves one qubit out of a register and leaves a hole, and `array.set` moves a qubit back into the hole.

Every body is a dataflow graph, Kirin's `DiGraph`.
A kernel is one graph, and its yield is the return value.
A graph runs each node once the values that the node reads exist, so the text order of the nodes carries no meaning.

```text
stage @kernel fn @main() -> Int;

specialize @kernel fn @main() -> Int digraph ^main() {
  %a0 = alloc;
  %a1 = h %a0;
  %m = measure Z %a1;
  %n = constant 0 -> Int;
  yield %n;
}
```

`measure Z` and `measure X` read a qubit in the Z or the X basis. A measurement consumes the qubit and returns a `Bool`, which is true for the outcome one.
Two measurements of different qubits have no fixed order, so code reads each outcome by its result value.

`if`, `for` and `while` each own graphs.
A statement hands its operands to the ports of its graph in order.
Kirin lists the edge ports of a graph first and its capture ports after them.
An edge port carries a linear value or a value that a loop changes, and a capture carries a classical value that stays the same in every run.

```text
%b3 = if %one (%b2) then digraph ^fix(%q: Qubit) {
  %q1 = x %q;
  yield %q1;
} else digraph ^keep(%q: Qubit) {
  yield %q;
} -> Qubit;
%r3 = for %zero..%n step %one (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 3]) {
  %r1, %a0 = array.take(%r, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
  %a1 = h %a0;
  %r2 = array.set(%r1, %k, %a1):Array[Qubit; 3] -> Array[Qubit; 3];
  yield %r2;
} -> Array[Qubit; 3];
%d2 = while (%d1, %theta) do digraph ^attempt(%d: Qubit) capture(%t: Float) {
  %anc = alloc;
  %a1 = h %anc;
  %a2 = rz(%t) %a1;
  %d3, %a3 = cx %d, %a2;
  %m = measure Z %a3;
  %done = not %m -> Bool;
  yield %done, %d3;
} -> Qubit;
```

Port 0 of a `for` graph receives the index. The bounds and the index are all `Int` or all `u64`. A loop whose index reads an array uses `u64`.
A `while` runs its graph at least once, and the first yield is the stop flag.

`measure` returns a `Bool`, and `measure_register` consumes the register and returns an `Array[Bool; N]`.
A lost atom reads as `false`. The IR has no loss outcome, and only the ppvm measurement record shows a loss.
Kirin's `kirin-bitwise` dialect gives `and`, `or`, `xor` and `not` on `Bool` and `Int`, and `shl` and `shr` on `Int`.

## Arrays and vectors

The array and vector dialects follow the dialects of bloqade-qec. Each statement is pure and names its type after a colon, as in `array.get(%bits, %i):Array[Bool; 3] -> Bool`.

- `Array[T; n]` holds `n` elements of type `T`. The type fixes the length `n`.
- An index is a `u64`, such as `%zero = constant 0 -> u64;`. The parser reads an integer literal as an `Int`, and the verifier accepts a nonnegative literal for a `u64` constant.
- `alloc_register(n)` allocates `n` qubits, and `split(k)` divides a register before element `k`. Both take the number as an attribute.
- `array.splat`, `array.get`, `array.set` and `array.and` build and read arrays of classical values. `array.get` copies an element.
- `array.take` moves a qubit out of an `Array[Qubit; n]`. It returns the array with a hole at the index and the qubit. `array.set` fills a hole with a qubit.
- `Vector[T]` holds classical values, and only the run time knows its length. `vector.new`, `vector.get`, `vector.set`, `vector.len` and `vector.to_mask` work on it.

```text
%r1, %a = array.take(%r0, %zero):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
%a1 = h %a;
%r2 = array.set(%r1, %zero, %a1):Array[Qubit; 2] -> Array[Qubit; 2];
```

The verifier follows the holes of each register in one graph. It rejects a take from a hole, a set into a full element, and any other use of a register with a hole, such as `measure_register` or a yield. An index that only the run time knows makes the holes unknown after a set, and the verifier then checks nothing more on that register. ppvm reads the qubit of a take at a run-time index from a register table, so the set at that index must put back the same qubit.

The gates are `x`, `y`, `z`, `h`, `s`, `s_dag`, `t`, `t_dag`, `sqrt_x`, `sqrt_x_dag`, `sqrt_y`, `sqrt_y_dag`, `rx`, `ry`, `rz`, `u3`, `phased_xz`, `cx`, `cy`, `cz`, `swap` and `ccz`.
Angles are in turns, so an angle of 0.5 is a rotation by pi.

## Noise

The noise dialect adds random errors that act on qubits like gates. Each probability is an `f64` from 0 to 1.

```text
%q1 = depolarize(%p) %q0;
%a1, %b1 = depolarize2(%p) %a0, %b0;
%q2 = pauli_channel(%px, %py, %pz) %q1;
%q3 = qubit_loss(%p) %q2;
%a2, %b2 = pauli_channel2(%ix, %iy, ..., %zz) %a1, %b1;
%q4 = qubit_leakage(%p0, %p1) %q3;
%a3, %b3 = correlated_loss(%p) %a2, %b2 -> Qubit, Qubit;
```

`rewrite::passes::add_noise(&mut program, stage, NoiseModel { one_qubit, two_qubit })` adds `depolarize2` after each two-qubit gate and `depolarize` on each qubit of every other gate.
ppvm writes each channel as one instruction: `depolarize`, `depolarize2`, `paulierror`, `twoqubitpaulierror`, `loss`, `leakage` and `correlatedloss`.
ppvm has no correlated loss of three or more atoms, so the emitter rejects it.

## Calls and tuples

A kernel can return several values.
Its signature names them as a tuple, and its graph yields one value for each element.
A `call.named` requires one live specialization of its callee in the same stage. The call has one result for each return element.
No value has a tuple type, so each qubit of a call stays its own linear value.

```text
stage @kernel fn @prepare(Qubit) -> (Qubit, Bool);

specialize @kernel fn @prepare(Qubit) -> (Qubit, Bool) digraph ^prepare(%q: Qubit) {
  %a = alloc;
  %q1 = h %q;
  %q2, %a1 = cx %q1, %a;
  %m = measure Z %a1;
  yield %q2, %m;
}

%q1, %m1 = call.named @prepare(%q0) -> Qubit, Bool;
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

## Examples

- [bell.kirin](examples/bell.kirin) takes two qubits out of a register, entangles them with `h` and `cx`, and sets them back.
- [grover.kirin](examples/grover.kirin) searches three qubits for the item 101 with a `for` loop and `ccz`.
- [rz_injection.kirin](examples/rz_injection.kirin) repeats a measured rotation in a `while` loop until the ancilla reads 0.
- `ppvm` prints the ppvm text of a kernel. With the `ppvm` feature and a shot count, it runs the kernel and counts the outcomes.
- `dot` prints the Graphviz text of a kernel. With `--full`, it shows every statement, port and yield.

```sh
nix develop -c cargo run -q -p squin --example ppvm -- crates/squin/examples/bell.kirin
```

```sh
nix develop -c cargo run -q -p squin --features ppvm --example ppvm -- crates/squin/examples/grover.kirin 1000
```

```sh
nix develop -c cargo run -q -p squin --example dot -- crates/squin/examples/rz_injection.kirin | nix shell nixpkgs#graphviz -c dot -Tsvg -o rz.svg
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
    dialects/      kernel.rs, control.rs, qubit.rs, register/, gate/, array.rs, vector.rs
    language.rs    the Squin language and its statement questions
    stage.rs       SquinStage and Program
    query.rs       questions about the kernels, graphs and names of a stage
  verify/
    typing/        Typed and the type rules: one file per dialect
    scope.rs  linearity.rs  holes.rs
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
The index is a constant on the first run and `Top` after it, so a take at the loop index has no fixed qubit.

`analysis::address` finds the qubit that each `Qubit` value names.
`address::analyze(&program, "kernel", "main")` returns an `Addresses` value, and `addresses.of(value)` returns the fact of one SSA value.
A qubit is named by the statement that allocates it and its position there, so a rerun of the statement gives the same name.
An `array.take` gives its result the qubit of the element, and an `array.set` puts its qubit at the element, so sets in another order move the qubits. At an index known only at run time, ppvm rejects a set that puts back another qubit.

## Emission

Each emitter is a Kirin interpreter with its own semantic key: `EmitPpvm` and `EmitDot`.
Each statement has an `Interpretable<Engine, Key>` rule, and the derived `Interpretable` of the language enums dispatches to it.
Each emitter walks a graph in dependency order, and the order among independent nodes follows the program text.
A rule that owns a graph walks that graph once, so a loop graph appears once in the output.

`emit::ppvm::emit` writes a `Squin` kernel as `.sst` source text for [ppvm](https://github.com/QuEraComputing/ppvm), QuEra's circuit simulator.
ppvm runs programs on vihaco, a stack machine with a `cpu` component and a `circuit` component.
A gate pushes its qubit indices, then its angles, and runs one `circuit::circuit` instruction.
A squin angle is in turns and ppvm reads radians, so the emitter multiplies each angle by `tau` before the rotation.
ppvm records each outcome as a `u32`: 0 for zero, 1 for one and 2 for a lost atom. `measure` compares the outcome with 1 and stores the `bool` in a local slot, and it frees the qubit. An X measurement writes `h` before the measurement.
An `if`, a `for` and a `while` become CPU labels and branches, so a program can branch on a measurement and loop until success.
ppvm has no `cy`, so the emitter writes `s_adj`, `cnot` and `s` on the target.
An allocation in a loop resets its qubit, because the index holds the state of the previous run.
An `array.take` at an index known only at run time, such as a loop index, reads the qubit index from a register table.
Each statement marks its first instruction with a `//` comment that shows the statement on one line, with nested graphs as `{...}`.
With the cargo feature `ppvm`, `emit::ppvm::bytecode` turns the text into `.ssb` bytecode through ppvm's own encoder.

`emit::dot::emit` draws a kernel as a Graphviz `digraph`, with one nested box for each nested graph.
`View::Simple` draws the gates, the allocations, the measurements and the boxes.
It folds constants and classical expressions into the labels, such as `rz(0.25)` and `if m = 1`, and it shows a taken element as `h r[i]`.
`View::Full` draws every statement, port and yield, and it labels each edge with the SSA name of its value.
A `Qubit` value is blue, a register is purple, and a classical value is gray.
The emitter skips the verifier, so it also draws a program that breaks a rule.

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
3. Read `src/rewrite/rules/cancel.rs` to see how a Kirin rewrite pattern reconnects qubits. Kirin's `RewriteDriver` then erases the gates that nothing reads.
4. Read `src/rewrite/inline/mod.rs` to see how a pass rebuilds a kernel graph.
5. Read `src/analysis/address/mod.rs` and `src/emit/ppvm/rules/qubit.rs` to follow a program from facts to a ppvm program.

## Verifier rules

`verify` reports each `Violation` with its `Rule`. Each rule reads one graph at a time.

- `Scope`: a graph reads only its ports, its captures and the results of its own nodes, and its nodes read each other in no cycle. The verifier checks this rule before the others.
- `Type`: each operand and result has the type that its statement needs. A constant index lies within its array. A loop has one result for each edge port that its graph carries.
- `SingleUse`: each qubit and register of a graph has exactly one use in that graph.
- `Capture`: a capture holds a classical value, and the kernel graph has no capture.
- `Hole`: an `array.take` reads a full element, an `array.set` fills a hole, and every other statement and yield reads a register with no hole.
- `Call`: `verify::calls` reports recursion and calls whose name identifies zero or several live kernel specializations. It reports a wrong argument or result as `Type` or `Arity`.

The verifier checks linear values by their use count and the holes of each register.
It does not follow a qubit through a loop.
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
