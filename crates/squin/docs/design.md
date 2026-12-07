# squin: a linear dataflow dialect on Kirin

## 1. Core invariant

Every body is a dataflow graph, and every qubit value is linear. A node runs once its operands exist, so the text order of the nodes carries no meaning. A gate consumes its input wires and returns new ones, so the wires of a qubit spell out the order of its gates.

```
%a0 = alloc;
%a1 = h %a0;           // h consumes %a0 and returns %a1
%a2, %m = measure %a1; // the next wire and the outcome
free %a2;
```

## 2. Value types

A linear value has exactly one use in each graph. A classical value has any number of uses. Code reads a measurement outcome by its result value, so two measurements of different qubits need no fixed order.

| Type | Kind | Rule |
|---|---|---|
| `Wire` | linear | one use in each graph |
| `Tensor[Wire; 2, 3]` | linear | `tensor.update` reaches its elements |
| `Int`, `Float`, `Bool`, `MeasurementResult` | classical | any number of uses |
| `Tensor[Bool; 6]`, `Tensor[MeasurementResult; 2, 3]` | classical | immutable |
| `(Wire, MeasurementResult)` | signatures only | one value for each element |

## 3. Statement structs

Each statement is one Rust struct. Kirin derives the parser, the printer and the builders from the attributes. The `format` string is the text form, and each `#[kirin(type = ...)]` fixes the type of a result.

```rust
#[derive(Dialect, HasParser, PrettyPrint)]
#[kirin(builders, type = SquinType)]
#[chumsky(format = "$measure {wire}")]
pub struct Measure {
    pub wire: SSAValue,
    #[kirin(type = SquinType::Wire)]
    pub wire_out: ResultValue,
    #[kirin(type = SquinType::MeasurementResult)]
    pub result: ResultValue,
}

// Nine structs cover all 22 gates. A name field picks the gate of a family.
#[kirin(pure, builders, type = SquinType)]
#[chumsky(format = "{name} {wire}")]
pub struct Pauli { pub name: PauliName, pub wire: SSAValue, pub wire_out: ResultValue }
```

The `Squin` language wraps one enum for each dialect. Kirin's own dialects supply the constants, the arithmetic, the comparisons and the calls.

```rust
pub enum Squin {
    #[wraps] Kernel(Kernel),
    #[wraps] Call(Call<SquinType>),
    #[wraps(...)] Qubit(QubitOp),
    #[wraps(...)] Register(RegisterOp),
    #[wraps(...)] Gate(Gate),
    #[wraps(...)] Tensor(TensorOp),
    #[wraps(...)] Control(Control),
    // The other variants wrap Constant, Arith, Cmp, Bitwise, Noise and Measurement.
}
```

| Dialect | Statements |
|---|---|
| `kernel` | `fn` |
| `control` | `if`, `for`, `while` |
| `qubit` | `alloc`, `free`, `measure`, `reset` |
| `gate` | `x`, `y`, `z`, `h`, `s`, `t`, `sqrt_x`, `sqrt_y` and their adjoints, `rx`, `ry`, `rz`, `u3`, `phased_xz`, `cx`, `cy`, `cz`, `swap`, `ccz` |
| `register` | `alloc_register`, `free_register`, `measure_register`, `pack`, `split`, `join`, `length` |
| `tensor` | `tensor.new`, `tensor.get`, `tensor.set`, `tensor.len`, `tensor.offset`, `tensor.update` |
| `measurement` | `is_zero`, `is_one`, `is_lost` |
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
%d2, %t1 = while (%d1, %theta) do digraph ^inject(%d: Wire, %t: Float) {
  %anc = alloc;
  %a1 = h %anc;
  %a2 = rz(%t) %a1;
  %d3, %a3 = cx %d, %a2;
  %a4, %m = measure %a3;
  free %a4;
  %done = is_zero %m;
  %two = constant 2.0 -> Float;
  %t2 = mul %t, %two -> Float;
  yield %done, %d3, %t2;    // stop flag first, then the carried ports
} -> Wire, Float;
```

![rz_injection](figures/rz_injection.svg)

- `for %start..%end step %s (...)`: port 0 receives the index.
- `while`: a do-while loop. The first yield is the stop flag.
- `if`: both arms have the same ports.

## 6. Tensors

A tensor has a shape, and its last axis varies fastest. `tensor.update` runs a graph on selected cells and writes each yield back to its cell. The other cells pass through unchanged. One update can select cells from several tensors, such as `%a [(%i)], %b [(%j)]`, so a gate between two registers needs no nested update. The ports take the cells tensor by tensor, and each tensor has one result. Extra operands in parentheses become ports after the cell ports, and the yields after the cell yields become extra results, so a body can use an ancilla.

```
%grid = alloc_register %size -> Tensor[Wire; 2, 3];
%out = tensor.update %grid [(%zero, %two), (%one, %zero)] do digraph ^pair(%a: Wire, %b: Wire) {
  %first = h %a;
  %left, %right = cx %first, %b;
  yield %left, %right;      // written back to (0, 2) and (1, 0)
} -> Tensor[Wire; 2, 3];
```

```rust
pub enum TensorOp {
    New(New), Get(Get), Set(Set), Len(Len), Offset(Offset),
    Update(TensorUpdate),
}

pub struct TensorUpdate {
    pub tensors: Vec<SSAValue>,
    pub indices: Vec<SSAValue>,   // the cells, flattened in axis order, tensor by tensor
    pub groups: Groups,           // the shape and the cell count of each tensor
    pub inputs: Vec<SSAValue>,    // the extra wires, such as an ancilla
    pub body: DiGraph,
    pub results: Vec<ResultValue>, // one for each tensor
    pub outputs: Vec<ResultValue>, // one for each extra wire
}
```

![grid_pair](figures/grid_pair.svg)

`tensor.update` is close to StableHLO `scatter`: indices plus a body that computes each new element, and a new tensor as the result. The verifier rejects a cell that an update selects twice and a tensor that an update names twice.

## 7. Kernels and calls

A kernel can return several values. Its signature names them as a tuple, and a call has one result for each element. No value has a tuple type, so each wire stays its own linear value.

```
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
        typing.expect(self.wire, SquinType::Wire);
        typing.expect(self.wire_out, SquinType::Wire);
        typing.expect(self.result, SquinType::MeasurementResult);
    }
}

impl<I: SparseForwardInterp> Interpretable<I, ForwardEval> for Measure {
    fn interpret(&self, interp: &mut I) -> Result<I::Effect, I::Error> {
        let qubit = interp.read(self.wire)?;
        interp.write(self.wire_out, qubit)?;      // the same qubit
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

Each rule reads one graph at a time. The verifier counts the uses of each linear value. It does not follow a qubit through a loop or a register.

| Rule | Check |
|---|---|
| `Scope` | A graph reads only its ports and its own nodes, and it has no cycle. |
| `Type` | Each operand has the type that its statement needs. |
| `SingleUse` | Each linear value has exactly one use in its graph. |
| `Capture` | A capture holds only a classical value. |
| `Call` | Each call names one live kernel, and no kernel reaches itself. |

```
[SingleUse] %b0 has the linear type Wire and 2 uses.
[SingleUse] %a1 has the linear type Wire and 2 uses.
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
cpu::cpu.const u64, 1            // %a4, %m = measure %a3
circuit::circuit.measure
...
cpu::cpu.cond_br @l1, @l0
```

## 12. Alternatives and limits

- **Alternatives:** a CFG of blocks with `circuit` regions, qubit references that gates change in place, and a record token that orders measurements. Each one adds a boundary or a hidden order that the graph form avoids.
- **Limits:** a wire tensor has one form of element access, `tensor.update`. An update of two or more cells of one wire tensor needs constant coordinates, and an update of one cell in total at run-time coordinates must yield its own qubit back to the cell. `alloc_register` takes a size that its result type already gives. ppvm needs a kernel without calls, and it records independent measurements in the node order of the graph.
