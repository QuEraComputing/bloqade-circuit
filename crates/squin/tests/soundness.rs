//! Check that the ppvm emitter writes every kernel that the verifier accepts.
//!
//! The kernels are straight-line code with constant indices, so the address
//! analysis knows each qubit, and each failure of the emitter is a bug.
//!
//! The test builds many small kernels from a fixed sequence of random numbers.
//! Some kernels break a rule on purpose. The verifier rejects a kernel that
//! uses a spent qubit again, takes one element twice, or sets into a full
//! element. The verifier accepts a kernel that moves an outside qubit into
//! the register, so the emitter must write it.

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

/// Write a kernel on a register of `SIZE` qubits and track its qubits.
struct Builder {
    random: Random,
    lines: Vec<String>,
    /// The number of names that the builder has made.
    names: usize,
    register: String,
    /// The qubits outside the register that no statement has consumed.
    qubits: Vec<String>,
    /// A qubit that a statement has consumed, for a second use on purpose.
    spent: Option<String>,
}

impl Builder {
    fn new(seed: u64) -> Self {
        let mut lines = vec![format!("%n = constant {SIZE} -> Int;")];
        lines.extend((0..SIZE).map(|index| format!("%i{index} = constant {index} -> u64;")));
        lines.push(format!(
            "%r = alloc_register({SIZE}) -> {};",
            register_type()
        ));
        Self {
            random: Random(seed),
            lines,
            names: 0,
            register: "%r".to_string(),
            qubits: Vec::new(),
            spent: None,
        }
    }

    fn name(&mut self, prefix: &str) -> String {
        self.names += 1;
        format!("%{prefix}{}", self.names)
    }

    /// Remove a random live qubit. A small share of the calls return a spent qubit.
    fn take_qubit(&mut self) -> Option<String> {
        if self.random.chance(5) && self.spent.is_some() {
            return self.spent.clone();
        }
        if self.qubits.is_empty() {
            return None;
        }
        let qubit = self.qubits.remove(self.random.below(self.qubits.len()));
        self.spent = Some(qubit.clone());
        Some(qubit)
    }

    fn alloc(&mut self) {
        let qubit = self.name("w");
        self.lines.push(format!("{qubit} = alloc;"));
        self.qubits.push(qubit);
    }

    fn gate(&mut self) {
        let Some(qubit) = self.take_qubit() else {
            return;
        };
        let next = self.name("w");
        self.lines.push(format!("{next} = h {qubit};"));
        self.qubits.push(next);
    }

    /// Take one or two random elements out of the register, with an outside qubit half of the time, and set qubits back.
    ///
    /// The step puts `h` on some of the qubits and sets them back in a random
    /// order, so an outside qubit can move into the register. A small share
    /// of the steps take one element twice or set into a full element.
    fn update(&mut self) {
        let mut cells: Vec<usize> = (0..1 + self.random.below(2))
            .map(|_| self.random.below(SIZE))
            .collect();
        let mut values: Vec<String> = Vec::new();
        for cell in &cells {
            let (hole, qubit) = (self.name("r"), self.name("w"));
            self.lines.push(format!(
                "{hole}, {qubit} = array.take({}, %i{cell}):{ty} -> {ty}, Qubit;",
                self.register,
                ty = register_type(),
            ));
            self.register = hole;
            values.push(qubit);
        }
        if self.random.chance(50)
            && let Some(outside) = self.take_qubit()
        {
            values.push(outside);
        }
        for value in &mut values {
            if self.random.chance(50) {
                let next = self.name("w");
                self.lines.push(format!("{next} = h {value};"));
                *value = next;
            }
        }
        if self.random.chance(5) {
            cells[0] = (cells[0] + 1) % SIZE;
        }
        for cell in cells {
            let value = values.remove(self.random.below(values.len()));
            let register = self.name("r");
            self.lines.push(format!(
                "{register} = array.set({}, %i{cell}, {value}):{ty} -> {ty};",
                self.register,
                ty = register_type(),
            ));
            self.register = register;
        }
        self.qubits.extend(values);
    }

    /// Finish the kernel: free every outside qubit and the register.
    fn finish(mut self) -> String {
        for qubit in std::mem::take(&mut self.qubits) {
            self.lines.push(format!("free {qubit};"));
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
    format!("Array[Qubit; {SIZE}]")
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
