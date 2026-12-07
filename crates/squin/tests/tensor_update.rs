mod common;

use squin::Rule;

const BELL: &str = include_str!("../examples/bell.kirin");

#[test]
fn updates_reject_aliases_bounds_and_the_flat_offset_form() {
    for (definition, expected) in [
        ("constant 0 -> Int", "distinct cells"),
        ("constant 2 -> Int", "axis 0 of length 2"),
        ("constant -1 -> Int", "axis 0 of length 2"),
    ] {
        let text = BELL.replace("constant 1 -> Int", definition);
        let Err(common::Rejected::Invalid(issues)) = common::check(&text) else {
            panic!("The verifier must reject the coordinates.")
        };
        assert!(
            issues
                .iter()
                .any(|issue| issue.to_string().contains(expected)),
            "{issues:?}"
        );
    }
    let flat = BELL.replace("[(%zero), (%one)]", "(%zero, %one)");
    assert!(matches!(
        common::check(&flat),
        Err(common::Rejected::Parse(_))
    ));
}

#[test]
fn each_selected_wire_has_one_port_and_one_linear_yield() {
    for (from, to, rule) in [
        ("yield %a4, %b1", "yield %a4, %a4", Rule::SingleUse),
        ("yield %a4, %b1", "yield %a4", Rule::Type),
        ("[(%zero), (%one)]", "[(%zero)]", Rule::Type),
        ("%b0: Wire", "%b0: Bool", Rule::Type),
    ] {
        let text = BELL.replace(from, to);
        let Err(common::Rejected::Invalid(issues)) = common::check(&text) else {
            panic!("The verifier must reject the update.")
        };
        assert!(
            issues.iter().any(|issue| issue.rule() == rule),
            "{issues:?}"
        );
    }
}

#[test]
fn the_update_preserves_unselected_wires_and_writes_yields_in_order() {
    let text = BELL
        .replace("constant 2 -> Int", "constant 3 -> Int")
        .replace("constant 1 -> Int", "constant 2 -> Int")
        .replace("[(%zero), (%one)]", "[(%zero, %zero), (%zero, %one)]")
        .replace("Wire; 2]", "Wire; 1, 3]")
        .replace("MeasurementResult; 2]", "MeasurementResult; 1, 3]")
        .replace("yield %a4, %b1", "yield %b1, %a4");
    let program = common::check(&text).unwrap();
    let gates = common::gates(&program);
    let expected = "x 0\nx 0\nh 0\ncnot 0 2\nmeasure 2\nmeasure 1\nmeasure 0\n";
    assert_eq!(gates, expected);
}

#[cfg(feature = "ppvm")]
#[test]
fn the_bell_measurements_agree() {
    let outcomes = common::ppvm::run(&common::check(BELL).unwrap());
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0], outcomes[1]);
}

#[cfg(feature = "ppvm")]
#[test]
fn a_classical_update_preserves_the_input_tensor() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let program = common::kernel(
        "",
        "
        %zero = constant 0 -> Int;
        %one = constant 1 -> Int;
        %off = constant false -> Bool;
        %on = constant true -> Bool;
        %input = tensor.new %off, %on -> Tensor[Bool; 2];
        %out = tensor.update %input [(%zero), (%one)] do digraph ^swap(%a: Bool, %b: Bool) {
            yield %b, %a;
        } -> Tensor[Bool; 2];
        %before = tensor.get %input, %zero -> Bool;
        %after = tensor.get %out, %zero -> Bool;
        %changed = xor %before, %after -> Bool;
        %q = alloc;
        %q1 = if %changed (%q) then digraph ^yes(%a: Wire) { %x = x %a; yield %x; }
            else digraph ^no(%b: Wire) { yield %b; } -> Wire;
        %wire, %m = measure %q1;
        free %wire; yield %zero;",
    );
    assert_eq!(common::ppvm::run(&program), [One]);
}
