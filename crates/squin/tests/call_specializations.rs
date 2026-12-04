mod common;

use kirin::prelude::*;
use squin::rewrite::inline::{InlineError, inline};
use squin::{Rule, Violation, verify};

const DECLARATIONS: &str = "stage @kernel fn @helper(Any) -> Int;
    stage @kernel fn @main() -> Int;";

const SPECIFIC: &str = "specialize @kernel fn @helper(Int) -> Int digraph ^int(%x: Int) {
    yield %x;
}";

const GENERIC: &str = "specialize @kernel fn @helper(Any) -> Int digraph ^any(%x: Any) {
    %zero = constant 0 -> Int;
    yield %zero;
}";

#[test]
fn a_named_call_requires_one_live_specialization_in_either_order() {
    let main = "specialize @kernel fn @main() -> Int digraph ^main() {
        %one = constant 1 -> Int;
        %result = call.named @helper(%one) -> Int;
        yield %result;
    }";
    for (first, second) in [(SPECIFIC, GENERIC), (GENERIC, SPECIFIC)] {
        let text = format!("{DECLARATIONS}\n{first}\n{second}\n{main}");
        let mut program = common::check(&text).unwrap();
        let before = program.sprint();
        let violations = verify::calls(&program, "kernel").unwrap_err();
        let [Violation::AmbiguousCallee(error)] = violations.as_slice() else {
            panic!("Expected an ambiguous call to @helper. Got {violations:?}.");
        };
        assert_eq!(error.name, "helper");
        assert_eq!(error.count, 2);
        assert!(
            matches!(inline(&mut program, "kernel"), Err(InlineError::AmbiguousCallee(e)) if e == *error)
        );
        assert_eq!(program.sprint(), before);
    }
}

#[test]
fn rewrites_keep_each_callers_specialization_signature() {
    let main = "specialize @kernel fn @main() -> Int digraph ^main() {
        %one = constant 1 -> Int;
        yield %one;
    }";
    let specific = SPECIFIC.replace("yield %x;", "%one = call.named @main() -> Int; yield %one;");
    let text = format!("{DECLARATIONS}\n{specific}\n{GENERIC}\n{main}");
    let mut program = common::check(&text).unwrap();
    verify::calls(&program, "kernel").unwrap();
    assert_eq!(inline(&mut program, "kernel").unwrap(), 1);
    assert_eq!(inline(&mut program, "kernel").unwrap(), 0);
    let target = program.stage_by_name("kernel").unwrap();
    let stage = program.stage(target).unwrap().squin().unwrap();
    verify(stage).unwrap();
    let id = program.resolve_staged_function("helper", target).unwrap();
    let specs = squin::ir::query::live(id.expect_info(stage));
    assert_eq!(specs.len(), 2);
    for spec in specs {
        let body = squin::ir::query::kernel_graph(stage, *spec.definition()).unwrap();
        let port = squin::ir::query::ports(stage, body)[0];
        assert_eq!(spec.signature().params(), &[*port.expect_info(stage).ty()]);
    }
}

#[test]
fn a_call_must_fit_the_only_live_specialization() {
    let main = "specialize @kernel fn @main() -> Int digraph ^main() {
        %flag = constant true -> Bool;
        %result = call.named @helper(%flag) -> Int;
        yield %result;
    }";
    let program = common::check(&format!("{DECLARATIONS}\n{SPECIFIC}\n{main}")).unwrap();
    let violations = verify::calls(&program, "kernel").unwrap_err();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].rule(), Rule::Type);
}
