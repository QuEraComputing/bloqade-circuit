# squin: a linear dataflow dialect on Kirin

## 1. Core invariant

Every body is a dataflow graph, and every qubit value is linear. A node runs once its operands exist, so the text order of the nodes carries no meaning. A gate consumes its `Qubit` operands and returns new values, so the chain of values of one qubit spells out the order of its gates.

```
%a0 = alloc;
%a1 = h %a0;           // h consumes %a0 and returns %a1
%m = measure Z %a1;    // measure consumes %a1 and returns a Bool

```

## 2. Value types

A linear value has exactly one use in each graph. A classical value has any number of uses. A measurement consumes its qubit and returns a `Bool`, which is true for the outcome one. A lost atom reads as `false`, and only the ppvm record shows the loss. Two measurements of different qubits need no fixed order.

| Type | Kind | Rule |
|---|---|---|
| `Qubit` | linear | one use in each graph |
| `Array[Qubit; 3]` | linear | `array.take` and `array.set` move its qubits |
| `Int`, `Float`, `Bool`, `Bool` | classical | any number of uses |
| `Array[Bool; 6]`, `Vector[Int]` | classical | immutable |
| `(Qubit, Bool)` | signatures only | one value for each element |

## 3. Statement structs

Each statement is one Rust struct. Kirin derives the parser, the printer and the builders from the attributes. The `format` string is the text form, and each `#[kirin(type = ...)]` fixes the type of a result.

```rust
#[derive(Dialect, HasParser, PrettyPrint)]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$measure {basis} {qubit}")]
pub struct Measure {
    pub basis: Basis, // Z or X
    pub qubit: SSAValue,
    #[kirin(type = SquinType::Bool)]
    pub result: ResultValue,
}

// Nine structs cover all 22 gates. A name field picks the gate of a family.
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name} {qubit}")]
pub struct Pauli { pub name: PauliName, pub qubit: SSAValue, pub qubit_out: ResultValue }
```

The `Squin` language wraps one enum for each dialect. Kirin's own dialects supply the constants, the arithmetic, the comparisons and the calls.

```rust
pub enum Squin {
    #[wraps] Kernel(Kernel),
    #[wraps] Call(Call<SquinType>),
    #[wraps(...)] Qubit(QubitOp),
    #[wraps(...)] Register(RegisterOp),
    #[wraps(...)] Gate(Gate),
    #[wraps(...)] Array(ArrayOp),
    #[wraps(...)] Vector(VectorOp),
    #[wraps(...)] Control(Control),
    // The other variants wrap Constant, Arith, Cmp, Bitwise, Noise, Array and Vector.
}
```

| Dialect | Statements |
|---|---|
| `kernel` | `fn` |
| `control` | `if`, `for`, `while` |
| `qubit` | `alloc`, `free`, `measure`, `reset` |
| `gate` | `x`, `y`, `z`, `h`, `s`, `t`, `sqrt_x`, `sqrt_y` and their adjoints, `rx`, `ry`, `rz`, `u3`, `phased_xz`, `cx`, `cy`, `cz`, `swap`, `ccz` |
| `register` | `alloc_register`, `free_register`, `measure_register`, `pack`, `length` |
| `array` | `array.splat`, `array.get`, `array.take`, `array.set`, `array.and` |
| `vector` | `vector.new`, `vector.get`, `vector.set`, `vector.len`, `vector.to_mask` |
| `noise` | `depolarize`, `depolarize2`, `pauli_channel`, `pauli_channel2`, `qubit_loss`, `qubit_leakage`, `correlated_loss` |

## 4. Graphs and ports

A kernel is one graph, and every control flow statement owns graphs of its own. A nested graph reads only its ports, so a pass can check, rewrite or draw each graph alone.

```rust
#[chumsky(format = "fn {:name}{sig} {body}")]
pub struct Kernel {
    #[kirin(callable_body)]
    pub body: DiGraph,
    pub sig: Signature<SquinType>,
}

#[chumsky(format = "$if {condition} ({inputs}) then {then_body} else {else_body}[ -> {results:type}]")]
pub struct If {
    pub condition: SSAValue,
    pub inputs: Vec<SSAValue>,
    pub then_body: DiGraph,
    pub else_body: DiGraph,
    pub results: Vec<ResultValue>,
}
```

The `inputs` fill the edge ports first and the captures after them. An edge port carries a linear value or a value that a loop changes. A capture carries a classical value that stays the same in every run.

## 5. Control flow

The example injects an `rz` rotation. It repeats the attempt until the ancilla reads 0, and it doubles the angle after each failure.

```
%d2, %t1 = while (%d1, %theta) do digraph ^inject(%d: Qubit, %t: Float) {
  %anc = alloc;
  %a1 = h %anc;
  %a2 = rz(%t) %a1;
  %d3, %a3 = cx %d, %a2;
  %m = measure Z %a3;
  %done = not %m -> Bool;
  %two = constant 2.0 -> Float;
  %t2 = mul %t, %two -> Float;
  yield %done, %d3, %t2;    // stop flag first, then the carried ports
} -> Qubit, Float;
```

![rz_injection](figures/rz_injection.svg)

- `for %start..%end step %s (...)`: port 0 receives the index.
- `while`: a do-while loop. The first yield is the stop flag.
- `if`: both arms have the same ports.

## 6. Arrays

The array and vector dialects follow the dialects of bloqade-qec. Each statement is pure and names its type after a colon. `array.get` copies a classical element. A qubit is linear, so `array.take` moves it out and leaves a hole, and `array.set` moves a qubit back into the hole.

As in qec, the type fixes the length of an array, and an index is a `u64`. An `ArrayElement` is a `Scalar(QubitType)` or a `Primitive(PrimitiveType)`, and a vector holds primitives only. `alloc_register(n)` takes its size as an attribute. `pack` builds a register from loose qubits, and `array.take` and `array.set` move one qubit out and back in. Kirin's parser reads every integer literal as an `i64`, so the verifier accepts `constant 0 -> u64` and `Scalar::typed` gives the `u64` value.

```
%zero = constant 0 -> u64;
%one = constant 1 -> u64;
%r1, %a = array.take(%r0, %zero):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
%r2, %b = array.take(%r1, %one):Array[Qubit; 2] -> Array[Qubit; 2], Qubit;
%a1 = h %a;
%a2, %b1 = cx %a1, %b;
%r3 = array.set(%r2, %zero, %a2):Array[Qubit; 2] -> Array[Qubit; 2];
%r4 = array.set(%r3, %one, %b1):Array[Qubit; 2] -> Array[Qubit; 2];
```

```rust
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "$array.take({vector}, {index}):{typ} -> {array_out:type}, {result:type}")]
pub struct Take {
    pub typ: ArrayType,
    pub vector: SSAValue, // the array, named as in qec
    #[kirin(type = SquinType::Number(ArithType::U64))]
    pub index: SSAValue,
    pub array_out: ResultValue, // the array with a hole at the index
    pub result: ResultValue,    // the qubit
}
```

Each take and each set consumes the array and returns a new one, so the single-use rule covers registers. The `Hole` rule follows the holes of each register in one graph. It rejects a take from a hole, a set into a full element, and any other read of a register with a hole.

## 7. Kernels and calls

A kernel can return several values. Its signature names them as a tuple, and a call has one result for each element. No value has a tuple type, so each qubit stays its own linear value.

```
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

ppvm gives each qubit one fixed index, so it needs a kernel without calls. `inline` checks every call first. Then Kirin's `Rewriter` clones each callee node into the graph of the call with an `IRMap`, moves the uses of each call result to the copied yield, and erases the call. Kirin's clone does not copy value names, so inlined values print with numbers such as `%13`.

```rust
squin::verify::calls(&program, "kernel")?;            // checks arity, types and recursion
squin::rewrite::inline::inline(&mut program, "kernel")?;
```

| Before `inline` | After `inline` |
|---|---|
| ![calls](figures/calls.svg) | ![calls_inline](figures/calls_inline.svg) |

## 8. Statement traits

Each meaning of a statement is one trait implementation. A new statement needs one struct and one implementation of each trait below.

| Trait | Meaning |
|---|---|
| `Threads` | which result continues which linear operand |
| `Typed` | the type rule |
| `Interpretable<_, ForwardEval>` | the address analysis |
| `Interpretable<_, EmitPpvm>` | ppvm code |
| `Interpretable<_, EmitDot>` | the Graphviz picture |

```rust
impl Typed for Measure {
    fn check<C: TypeCheck>(&self, typing: &mut C) {
        typing.expect(self.qubit, SquinType::Qubit);
        typing.expect(self.qubit_out, SquinType::Qubit);
        typing.expect(self.result, SquinType::Bool);
    }
}

impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for Measure {
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let qubit = interp.read(self.qubit)?;
        interp.write(self.qubit_out, qubit)?;      // the same qubit
        interp.write(self.result, I::Value::untracked())?;
        Ok(SparseForwardEffect::Next)
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for H {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.gate(self, "h", &[])
    }
}
```

## 9. Rewrite passes

A local rewrite is a Kirin pattern. The pattern matches from the last gate down into its producers. Kirin's driver repeats the rules until nothing matches.

```rust
#[rewrite_rule(language = Squin)]
fn h_h() {
    let g = op![H::h(x)];
    let r = op![H::h(g)];
    rewrite!(r, { replace!(r, x); })   // the driver then erases both gates
}
```

```rust
pub fn optimize(pipeline, stage) -> Result<usize, StagePassError> {
    for pass in [simplify, fold_phases, simplify] { rewrites += pass(pipeline, stage)?; }
}
```

| Pass | Effect |
|---|---|
| `simplify` | removes gate pairs such as `h h` and `cx cx`, and merges rotations |
| `fold_phases` | merges `t` and `s` phases across a `cx` |
| `inline` | copies each callee graph into its caller |
| `add_noise` | adds `depolarize` or `depolarize2` after each gate, as a `NoiseModel` says |

`swap swap` and `ccz ccz` cancel like the other self-inverse pairs.

## 10. Verifier rules

Each rule reads one graph at a time. The verifier counts the uses of each linear value and follows the holes of each register. It does not follow a qubit through a loop.

| Rule | Check |
|---|---|
| `Scope` | A graph reads only its ports and its own nodes, and it has no cycle. |
| `Type` | Each operand has the type that its statement needs. |
| `SingleUse` | Each linear value has exactly one use in its graph. |
| `Capture` | A capture holds only a classical value. |
| `Call` | Each call names one live kernel, and no kernel reaches itself. |
| `Hole` | A take reads a full element, a set fills a hole, and other statements read full registers. |

```
[SingleUse] %b0 has the linear type Qubit and 2 uses.
[SingleUse] %a1 has the linear type Qubit and 2 uses.
```

## 11. Kernel execution

`emit::ppvm` writes a kernel as ppvm `.sst` text. A loop stays a loop: the `while` becomes a label and a conditional branch. Each statement marks its first instruction with a comment.

```
cpu::cpu.label @l0
cpu::cpu.const u64, 1            // %anc = alloc
circuit::circuit.reset
cpu::cpu.const u64, 1            // %a1 = h %anc
circuit::circuit.h
...
cpu::cpu.const u64, 1            // %m = measure Z %a3
circuit::circuit.measure
cpu::cpu.const u32, 1
cpu::cpu.eq u32                  // true for the outcome one
...
cpu::cpu.cond_br @l1, @l0
```

## 12. Alternatives and limits

- **Alternatives:** a CFG of blocks with `circuit` regions, qubit references that gates change in place, and a record token that orders measurements. Each one adds a boundary or a hidden order that the graph form avoids.
- **Limits:** an array has one axis. If an index is known only at run time, the verifier cannot follow the holes after a set at that index, and ppvm needs the set at that index to put back the qubit that the take moved out. ppvm needs a kernel without calls, and it records independent measurements in the node order of the graph.
