//! Check the `while` loop in the parser, the verifier, the address analysis and the emitter.

mod common;

use kirin::prelude::*;
use squin::SquinStage;
use squin::analysis::address::{self, Address};
use squin::{Program, Rule, Squin, verify};

/// Entangle a data qubit with a fresh ancilla until the ancilla measures one.
const UNTIL_SUCCESS: &str = "
    %d0 = alloc;
    %d1 = while (%d0) do digraph ^attempt(%d: Wire) {
      %a0 = alloc;
      %a2 = h %a0;
      %d2, %a3 = cx %d, %a2;
      %a4, %ok = measure %a3;
      free %a4;
      %done = is_one %ok;
      yield %done, %d2;
    } -> Wire;
    free %d1;
    %n = constant 0 -> Int;
    yield %n;";

/// Verify the kernel and return the rule of each violation.
fn rules(body: &str) -> Vec<Rule> {
    let pipeline = common::kernel("", body);
    let stage: &StageInfo<Squin> = pipeline
        .stages()
        .next()
        .and_then(SquinStage::squin)
        .expect("the kernel has a stage");
    let violations = verify(stage).err().unwrap_or_default();
    violations
        .iter()
        .map(|violation| violation.rule())
        .collect()
}

/// Return the SSA value that the program text names `name`, such as `%d1`.
fn value(pipeline: &Program, name: &str) -> SSAValue {
    let stage = pipeline
        .stages()
        .next()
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
fn a_while_loop_prints_and_parses_again() {
    let printed = common::kernel("", UNTIL_SUCCESS).sprint();
    assert!(printed.contains("while ("), "{printed}");
    let mut again = Program::new();
    again.parse(&printed).expect("the printed text parses");
    assert_eq!(again.sprint(), printed);
}

#[test]
fn a_repeat_until_success_loop_verifies() {
    assert_eq!(rules(UNTIL_SUCCESS), []);
}

#[test]
fn a_while_loop_keeps_the_qubit_that_it_carries() {
    let pipeline = common::kernel("", UNTIL_SUCCESS);
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let fact = |name| addresses.of(value(&pipeline, name));
    assert!(matches!(fact("%d0"), Address::Wire(_)));
    for name in ["%d", "%d2", "%d1"] {
        assert_eq!(fact(name), fact("%d0"), "{name}");
    }
    assert_ne!(fact("%a4"), fact("%d0"));
    assert_eq!(fact("%ok"), Address::Top);
}

#[test]
fn a_while_body_that_reads_an_outer_wire_fails() {
    let body = "%d0 = alloc;
                %b = alloc;
                %d1 = while (%d0) do digraph ^attempt(%d: Wire) {
                  free %b;
                  %stop = constant true -> Bool;
                  yield %stop, %d;
                } -> Wire;
                free %d1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules(body), [Rule::Scope]);
}

#[test]
fn a_while_body_needs_a_stop_flag() {
    let body = "%d0 = alloc;
                %d1 = while (%d0) do digraph ^attempt(%d: Wire) {
                  %stop = constant 1 -> Int;
                  yield %stop, %d;
                } -> Wire;
                free %d1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(rules(body), [Rule::Type]);
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_reads_the_stop_flag_before_updating_its_loop_port() {
    use ppvm_vihaco::measurements::MeasurementOutcome;

    let program = common::kernel(
        "",
        "
        %flag = constant false -> Bool;
        %q = alloc;
        %last, %out = while (%flag, %q) do digraph ^step(%stop: Bool, %wire: Wire) {
            %next = constant true -> Bool;
            %flipped = x %wire;
            yield %stop, %next, %flipped;
        } -> Bool, Wire;
        %w, %m = measure %out;
        free %w;
        %zero = constant 0 -> Int;
        yield %zero;",
    );
    assert_eq!(common::ppvm::run(&program), [MeasurementOutcome::Zero]);
}
