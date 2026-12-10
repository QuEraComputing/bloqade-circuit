//! Check the qubit that the address analysis finds for each qubit.

use kirin::prelude::*;
use squin::Program;
use squin::SquinStage;
use squin::analysis::address::{self, Address, Addresses, QubitId};

mod flow;
mod qubits;

/// Parse a kernel `@main` with `parameters` and the graph nodes `body`, which must yield `%n`.
fn program(parameters: &str, body: &str) -> Program {
    let types: Vec<&str> = parameters
        .split(',')
        .filter_map(|parameter| parameter.split(':').nth(1))
        .map(str::trim)
        .collect();
    let signature = format!("fn @main({}) -> Int", types.join(", "));
    let text = format!(
        "stage @kernel {signature};
         specialize @kernel {signature} digraph ^main({parameters}) {{
           {body}
           yield %n;
         }}"
    );
    let mut pipeline = Program::new();
    pipeline.parse(&text).expect("the kernel parses");
    let stage = pipeline.stage_by_name("kernel").unwrap();
    if let Err(violations) =
        squin::verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap())
    {
        panic!("{violations:?}\n{text}");
    }
    pipeline
}

/// Return the SSA value that the program text names `name`, such as `%a1`.
fn value(pipeline: &Program, name: &str) -> SSAValue {
    let stage = pipeline
        .stage(pipeline.stage_by_name("kernel").unwrap())
        .and_then(SquinStage::squin)
        .unwrap();
    let wanted = name.trim_start_matches('%');
    let mut values = stage.ssa_arena().iter().filter_map(|item| item.as_ref());
    let found = values.find(|info| {
        let name = info
            .name()
            .and_then(|symbol| stage.symbol_table().resolve(symbol));
        name.map(String::as_str) == Some(wanted)
    });
    found
        .unwrap_or_else(|| panic!("the program names {name}"))
        .id()
}

/// Return the facts of `names`, in order.
fn facts(pipeline: &Program, addresses: &Addresses<'_>, names: &[&str]) -> Vec<Address> {
    names
        .iter()
        .map(|name| addresses.of(value(pipeline, name)))
        .collect()
}

fn qubit(fact: &Address) -> QubitId {
    fact.qubit()
        .unwrap_or_else(|| panic!("{fact:?} names no qubit"))
}
