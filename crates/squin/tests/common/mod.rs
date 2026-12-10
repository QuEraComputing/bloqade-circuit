//! Share the kernel parser of the squin tests.

use kirin::prelude::*;
use squin::SquinStage;
use squin::{Program, Squin};

#[cfg(feature = "ppvm")]
pub mod ppvm;

/// Parse a kernel with the parameters `parameters` and the graph nodes `body`.
///
/// `parameters` is a list such as `"%c: Bool, %a: Float"`, which become the
/// ports of the kernel graph. `body` ends with `yield` of one `Int`, which is
/// the return value of the one function `@main`.
#[allow(dead_code)]
pub fn kernel(parameters: &str, body: &str) -> Program {
    let types: Vec<&str> = parameters
        .split(',')
        .filter_map(|parameter| parameter.split(':').nth(1))
        .map(str::trim)
        .collect();
    let signature = format!("fn @main({}) -> Int", types.join(", "));
    let program = format!(
        "stage @kernel {signature};\n\
         specialize @kernel {signature} digraph ^main({parameters}) {{\n{body}\n}}\n"
    );
    let mut pipeline = Program::new();
    if let Err(error) = pipeline.parse(&program) {
        panic!("the kernel must parse: {error:?}\n{program}");
    }
    pipeline
}

/// Return the ppvm text `text` without the `//` comments behind its instructions.
///
/// Tests that check a sequence of instructions read this form, so a comment
/// on a line does not split the sequence.
#[allow(dead_code)]
pub fn instructions(text: &str) -> String {
    let lines = text.lines().map(|line| match line.find("//") {
        Some(start) => line[..start].trim_end(),
        None => line,
    });
    lines.collect::<Vec<_>>().join("\n") + "\n"
}

/// Tell why a program text does not give a verified program.
#[derive(Debug)]
#[allow(dead_code)]
pub enum Rejected {
    Parse(kirin::parsers::FunctionParseError),
    Invalid(Vec<squin::Violation>),
}

/// Parse `text` and verify every function of its stage `@kernel`.
#[allow(dead_code)]
pub fn check(text: &str) -> Result<Program, Rejected> {
    let mut pipeline = Program::new();
    pipeline.parse(text).map_err(Rejected::Parse)?;
    let stage = pipeline
        .stage_by_name("kernel")
        .expect("the text declares @kernel");
    squin::verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap())
        .map_err(Rejected::Invalid)?;
    Ok(pipeline)
}

/// Name one gate that a kernel applies, with the fixed indices of its qubits.
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub struct Applied {
    pub gate: String,
    pub qubits: Vec<u32>,
    pub angles: Vec<f64>,
}

/// Return the gates that the kernel graph of `@main` of the stage `@kernel` applies, in graph order.
///
/// The address analysis names the qubit of each qubit. Each `alloc` gets the
/// next index. An angle must be a float constant or a sum, a difference, a
/// product or a negation of such constants.
#[allow(dead_code)]
pub fn applied(pipeline: &Program) -> Vec<Applied> {
    use squin::Threads;
    use squin::analysis::address;
    use squin::ir::dialects::gate::Gate;
    use squin::ir::dialects::qubit::QubitOp;
    use squin::ir::query;

    let addresses = address::analyze(pipeline, "kernel", "main").expect("the analysis runs");
    let stage = pipeline
        .stage(pipeline.stage_by_name("kernel").unwrap())
        .and_then(SquinStage::squin)
        .unwrap();
    let body = query::kernel_graph(stage, addresses.definition()).expect("@main is a kernel");
    let mut indices = std::collections::HashMap::new();
    let mut gates = Vec::new();
    let statements = query::graph_order(stage, body).expect("the graph has no cycle");
    for statement in statements {
        match statement.definition(stage) {
            Squin::Qubit(QubitOp::Alloc(alloc)) => {
                let qubit = addresses.of(alloc.qubit).qubit().expect("a fresh qubit");
                let next = indices.len() as u32;
                indices.insert(qubit, next);
            }
            Squin::Gate(gate) => {
                let (name, angles) = match gate {
                    Gate::Pauli(pauli) => (format!("{:?}", pauli.name), Vec::new()),
                    Gate::H(_) => ("H".to_string(), Vec::new()),
                    Gate::Root(root) => (format!("{:?}", root.name), Vec::new()),
                    Gate::Rotation(rotation) => {
                        (format!("{:?}", rotation.name), vec![rotation.angle])
                    }
                    Gate::Controlled(gate) => (format!("{:?}", gate.name), Vec::new()),
                    Gate::U3(u3) => ("U3".to_string(), vec![u3.theta, u3.phi, u3.lam]),
                    Gate::Swap(_) => ("Swap".to_string(), Vec::new()),
                    Gate::Ccz(_) => ("Ccz".to_string(), Vec::new()),
                    Gate::PhasedXZ(gate) => {
                        let angles = [gate.x_exponent, gate.z_exponent];
                        (
                            "PhasedXZ".to_string(),
                            [&angles[..], &[gate.axis_phase_exponent]].concat(),
                        )
                    }
                };
                let qubits = gate.threads().into_iter().map(|(qubit, _)| {
                    let qubit = addresses.of(qubit).qubit().expect("a known qubit");
                    indices[&qubit]
                });
                gates.push(Applied {
                    gate: name,
                    qubits: qubits.collect(),
                    angles: angles
                        .into_iter()
                        .map(|angle| float(stage, angle))
                        .collect(),
                });
            }
            _ => {}
        }
    }
    gates
}

/// Evaluate the float that the constant statements and the arithmetic before `value` compute.
fn float(stage: &StageInfo<Squin>, value: SSAValue) -> f64 {
    use kirin_arith::Arith;
    use squin::{ArithValue, Scalar};

    let statement = match *value.expect_info(stage).kind() {
        SSAKind::Result(statement, _) => statement,
        _ => panic!("an angle must come from a statement of the kernel graph"),
    };
    match statement.definition(stage) {
        Squin::Constant(constant) => match constant.value {
            Scalar::Number(ArithValue::F64(angle)) => angle,
            ref other => panic!("{other:?} is no float"),
        },
        Squin::Arith(Arith::Add { lhs, rhs, .. }) => float(stage, *lhs) + float(stage, *rhs),
        Squin::Arith(Arith::Sub { lhs, rhs, .. }) => float(stage, *lhs) - float(stage, *rhs),
        Squin::Arith(Arith::Mul { lhs, rhs, .. }) => float(stage, *lhs) * float(stage, *rhs),
        Squin::Arith(Arith::Neg { operand, .. }) => -float(stage, *operand),
        other => panic!("the angle comes from {other:?}"),
    }
}

/// Return the quantum instructions of the ppvm program of `@main`, one line each, such as `cnot 2 3`.
///
/// ppvm pushes each qubit index with `cpu::cpu.const u64` before the
/// instruction that acts on it. The function joins those indices to the
/// name of the instruction and drops every classical instruction.
#[allow(dead_code)]
pub fn gates(pipeline: &Program) -> String {
    let text = squin::emit::ppvm::emit(pipeline, "kernel", "main").unwrap();
    let mut qubits: Vec<&str> = Vec::new();
    let mut gates = String::new();
    for line in text
        .lines()
        .map(|line| line.split("//").next().unwrap().trim())
    {
        if let Some(index) = line.strip_prefix("cpu::cpu.const u64, ") {
            qubits.push(index);
        } else if let Some(name) = line.strip_prefix("circuit::circuit.") {
            gates.push_str(&format!("{name} {}\n", qubits.join(" ")));
            qubits.clear();
        }
    }
    gates
}
