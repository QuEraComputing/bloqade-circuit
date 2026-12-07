//! Check that the ppvm emitter writes every kernel that the verifier accepts.
//!
//! The kernels are straight-line code with constant coordinates, so the
//! address analysis knows each qubit, and each failure of the emitter is a bug.
//!
//! The test builds many small kernels from a fixed sequence of random numbers.
//! Some kernels break a rule on purpose. The verifier rejects a kernel that
//! uses a spent wire again, yields one wire twice, or selects one cell twice.
//! The verifier accepts a kernel whose update moves an outside wire into the
//! register, so the emitter must write it.

mod common;

use common::Rejected;
use squin::emit::ppvm;

/// Give the same sequence of numbers for the same seed.
struct Random(u64);

impl Random {
    /// Return a number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % bound
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

const SIZE: usize = 3;

/// Write a kernel on a register of `SIZE` qubits and track its wires.
struct Builder {
    random: Random,
    lines: Vec<String>,
    /// The number of names that the builder has made.
    names: usize,
    register: String,
    /// The wires outside the register that no statement has consumed.
    wires: Vec<String>,
    /// A wire that a statement has consumed, for a second use on purpose.
    spent: Option<String>,
}

impl Builder {
    fn new(seed: u64) -> Self {
        let mut lines = vec![format!("%n = constant {SIZE} -> Int;")];
        lines.extend((0..SIZE).map(|index| format!("%i{index} = constant {index} -> Int;")));
        lines.push(format!("%r = alloc_register %n -> {};", register_type()));
        Self {
            random: Random(seed),
            lines,
            names: 0,
            register: "%r".to_string(),
            wires: Vec::new(),
            spent: None,
        }
    }

    fn name(&mut self, prefix: &str) -> String {
        self.names += 1;
        format!("%{prefix}{}", self.names)
    }

    /// Remove a random live wire. A small share of the calls return a spent wire.
    fn take_wire(&mut self) -> Option<String> {
        if self.random.chance(5) && self.spent.is_some() {
            return self.spent.clone();
        }
        if self.wires.is_empty() {
            return None;
        }
        let wire = self.wires.remove(self.random.below(self.wires.len()));
        self.spent = Some(wire.clone());
        Some(wire)
    }

    fn alloc(&mut self) {
        let wire = self.name("w");
        self.lines.push(format!("{wire} = alloc;"));
        self.wires.push(wire);
    }

    fn gate(&mut self) {
        let Some(wire) = self.take_wire() else { return };
        let next = self.name("w");
        self.lines.push(format!("{next} = h {wire};"));
        self.wires.push(next);
    }

    /// Update one or two random cells, with an outside wire as an extra input half of the time.
    ///
    /// The body puts `h` on some of its wires and yields them in a random
    /// order, so an outside wire can move into the register. A small share
    /// of the bodies yield one wire twice.
    fn update(&mut self) {
        let cells: Vec<String> = (0..1 + self.random.below(2))
            .map(|_| format!("(%i{})", self.random.below(SIZE)))
            .collect();
        let extra = match self.random.chance(50) {
            true => self.take_wire(),
            false => None,
        };
        let count = cells.len() + usize::from(extra.is_some());
        let ports: Vec<String> = (0..count).map(|_| self.name("p")).collect();
        let mut body = Vec::new();
        let mut values = Vec::new();
        for port in &ports {
            match self.random.chance(50) {
                true => {
                    let next = self.name("p");
                    body.push(format!("{next} = h {port};"));
                    values.push(next);
                }
                false => values.push(port.clone()),
            }
        }
        let mut yields = Vec::new();
        while !values.is_empty() {
            yields.push(values.remove(self.random.below(values.len())));
        }
        if self.random.chance(5) {
            yields[0] = yields[count - 1].clone();
        }
        let types: Vec<String> = ports.iter().map(|port| format!("{port}: Wire")).collect();
        let (register, wire) = (self.name("r"), self.name("w"));
        let (results, inputs, tail) = match &extra {
            Some(input) => (
                format!("{register}, {wire}"),
                format!(" ({input})"),
                ", Wire",
            ),
            None => (register.clone(), String::new(), ""),
        };
        let graph = self.name("b");
        self.lines.push(format!(
            "{results} = tensor.update {} [{}]{inputs} do digraph ^{}({}) {{\n{}\nyield {};\n}} -> {}{tail};",
            self.register,
            cells.join(", "),
            &graph[1..],
            types.join(", "),
            body.join("\n"),
            yields.join(", "),
            register_type(),
        ));
        self.register = register;
        if extra.is_some() {
            self.wires.push(wire);
        }
    }

    /// Finish the kernel: free every outside wire and the register.
    fn finish(mut self) -> String {
        for wire in std::mem::take(&mut self.wires) {
            self.lines.push(format!("free {wire};"));
        }
        self.lines.push(format!("free_register {};", self.register));
        self.lines.push("yield %n;".to_string());
        format!(
            "stage @kernel fn @main() -> Int;\n\
             specialize @kernel fn @main() -> Int digraph ^main() {{\n{}\n}}\n",
            self.lines.join("\n")
        )
    }
}

fn register_type() -> String {
    format!("Tensor[Wire; {SIZE}]")
}

/// Return the text of the kernel that the seed selects.
fn kernel(seed: u64) -> String {
    let mut builder = Builder::new(seed);
    for _ in 0..builder.random.below(12) {
        match builder.random.below(4) {
            0 => builder.alloc(),
            1 => builder.gate(),
            _ => builder.update(),
        }
    }
    builder.finish()
}

#[test]
fn the_emitter_writes_every_kernel_that_the_verifier_accepts() {
    let (mut accepted, mut rejected) = (0, 0);
    for seed in 0..2000 {
        let text = kernel(seed);
        match common::check(&text) {
            Ok(pipeline) => {
                let result = ppvm::emit(&pipeline, "kernel", "main");
                assert!(result.is_ok(), "seed {seed}: {result:?}\n{text}");
                accepted += 1;
            }
            Err(Rejected::Invalid(_)) => rejected += 1,
            Err(error) => panic!("seed {seed}: the builder wrote bad text: {error:?}\n{text}"),
        }
    }
    assert!(accepted > 200, "the verifier accepted {accepted} kernels");
    assert!(rejected > 200, "the verifier rejected {rejected} kernels");
}
