//! Check that a kernel graph with gates and an `if` parses, prints and passes facts through the address analysis.

use kirin::prelude::*;
use squin::analysis::address::{self, Address};
use squin::{Program, SquinStage};

const BELL: &str = "
stage @kernel fn @main() -> Bool;

specialize @kernel fn @main() -> Bool digraph ^main() {
  %a0 = alloc;
  %b0 = alloc;
  %a2 = h %a0;
  %a1, %b2 = cx %a2, %b0;
  %m = measure Z %b2;
  free %a1;
  yield %m;
}
";

/// Prepare a data qubit with an ancilla and correct it when the ancilla measures one.
const CORRECTION: &str = "
stage @kernel fn @main() -> Bool;

specialize @kernel fn @main() -> Bool digraph ^main() {
  %data0 = alloc;
  %anc0 = alloc;
  %a1 = h %anc0;
  %data1, %a2 = cx %data0, %a1;
  %m = measure Z %a2;
  %data2 = if %m (%data1) then digraph ^correct(%t: Qubit) {
    %fixed = x %t;
    yield %fixed;
  } else digraph ^keep(%e: Qubit) {
    yield %e;
  } -> Qubit;
  %out = measure Z %data2;
  yield %out;
}
";

fn parse(text: &str) -> Program {
    let mut pipeline: Program = kirin::prelude::Program::new();
    pipeline.parse(text).expect("the program parses");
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

#[test]
fn a_kernel_graph_with_gates_prints_and_parses_again() {
    let printed = parse(BELL).sprint();
    assert!(printed.contains("digraph ^main"), "{printed}");
    assert_eq!(parse(&printed).sprint(), printed);
}

#[test]
fn gates_keep_the_qubit_of_each_qubit() {
    let pipeline = parse(BELL);
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let fact = |name| addresses.of(value(&pipeline, name));
    assert!(matches!(fact("%a0"), Address::Qubit(_)));
    assert_eq!(fact("%a2"), fact("%a0"));
    assert_eq!(fact("%a1"), fact("%a0"));
    assert_eq!(fact("%b2"), fact("%b0"));
    assert_ne!(fact("%a1"), fact("%b2"));
    assert_eq!(fact("%m"), Address::Top);
}

#[test]
fn a_correction_verifies_and_keeps_the_data_qubit() {
    let pipeline = parse(CORRECTION);
    let stage = pipeline.stage(pipeline.stage_by_name("kernel").unwrap());
    assert_eq!(
        squin::verify(stage.and_then(SquinStage::squin).unwrap()),
        Ok(())
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let fact = |name| addresses.of(value(&pipeline, name));
    for name in ["%data1", "%t", "%fixed", "%e", "%data2"] {
        assert_eq!(fact(name), fact("%data0"), "{name}");
    }
    assert_ne!(fact("%a2"), fact("%data0"));
    assert_eq!(fact("%m"), Address::Top);
}
